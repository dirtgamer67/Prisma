//! Timer im Kontrollzentrum. Läuft hier in Rust (nicht in der Oberfläche), damit er weiterläuft,
//! wenn das Panel zu ist, und auf allen Docks gleich aussieht. Kein Polling: Ein Thread schläft
//! per Condvar genau bis zum Ablauf und wacht bei jeder Änderung auf.
//! Ereignisse: `timer-changed` (Stand) und `timer-done` (abgelaufen).

use std::sync::{Condvar, LazyLock, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tauri::{AppHandle, Emitter};

/// Längster Timer: 24 Stunden.
const MAX_MS: u64 = 24 * 60 * 60 * 1000;

/// Zustand ohne Uhr – die Zeit kommt immer von außen (testbar).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Timer {
    /// Eingestellte Gesamtlänge (für den Fortschrittsring); 0 = kein Timer.
    duration_ms: u64,
    /// Restzeit, solange er pausiert.
    remaining_ms: u64,
    /// Ende, solange er läuft.
    ends_at: Option<Instant>,
}

/// So sieht die Oberfläche den Timer.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TimerInfo {
    pub duration_ms: u64,
    pub remaining_ms: u64,
    pub running: bool,
    /// Ende als Unix-Zeit (ms), solange er läuft – die Oberfläche zählt damit selbst herunter.
    pub ends_at_ms: Option<u64>,
}

impl Timer {
    fn remaining(&self, now: Instant) -> u64 {
        match self.ends_at {
            Some(end) => end.saturating_duration_since(now).as_millis() as u64,
            None => self.remaining_ms,
        }
    }

    pub fn info(&self, now: Instant, wall_ms: u64) -> TimerInfo {
        let remaining_ms = self.remaining(now);
        TimerInfo {
            duration_ms: self.duration_ms,
            remaining_ms,
            running: self.ends_at.is_some(),
            ends_at_ms: self.ends_at.map(|_| wall_ms + remaining_ms),
        }
    }

    pub fn start(&mut self, ms: u64, now: Instant) {
        let ms = ms.clamp(1000, MAX_MS);
        *self = Timer { duration_ms: ms, remaining_ms: ms, ends_at: Some(now + Duration::from_millis(ms)) };
    }

    pub fn pause(&mut self, now: Instant) {
        if self.ends_at.is_some() {
            self.remaining_ms = self.remaining(now);
            self.ends_at = None;
        }
    }

    pub fn resume(&mut self, now: Instant) {
        if self.ends_at.is_none() && self.remaining_ms > 0 {
            self.ends_at = Some(now + Duration::from_millis(self.remaining_ms));
        }
    }

    pub fn reset(&mut self) {
        *self = Timer::default();
    }

    /// Zeit dazugeben (z. B. „+1 min“); ohne Timer startet er damit.
    pub fn add(&mut self, ms: u64, now: Instant) {
        if self.duration_ms == 0 {
            return self.start(ms, now);
        }
        let room = MAX_MS.saturating_sub(self.remaining(now));
        let ms = ms.min(room);
        self.duration_ms = (self.duration_ms + ms).min(MAX_MS);
        match self.ends_at.as_mut() {
            Some(end) => *end += Duration::from_millis(ms),
            None => self.remaining_ms += ms,
        }
    }

    /// Abgelaufen? Dann zurück auf „kein Timer“ (die Länge merkt sich der Aufrufer für die Meldung).
    pub fn take_finished(&mut self, now: Instant) -> Option<u64> {
        let end = self.ends_at?;
        (end <= now).then(|| {
            let duration = self.duration_ms;
            self.reset();
            duration
        })
    }
}

static TIMER: LazyLock<(Mutex<Timer>, Condvar)> = LazyLock::new(|| (Mutex::new(Timer::default()), Condvar::new()));

fn wall_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// Wächter-Thread starten (beim Programmstart).
pub fn start(app: AppHandle) {
    let result = std::thread::Builder::new().name("timer".into()).spawn(move || {
        let (lock, wake) = &*TIMER;
        let Ok(mut timer) = lock.lock() else {
            log::error!("Timer gesperrt – Timer-Thread beendet");
            return;
        };
        loop {
            let now = Instant::now();
            if let Some(duration) = timer.take_finished(now) {
                log::info!("Timer nach {} s abgelaufen", duration / 1000);
                emit(&app, &timer);
                if let Err(err) = app.emit("timer-done", duration) {
                    log::error!("timer-done senden: {err}");
                }
            }
            let next = match timer.ends_at {
                Some(end) => wake.wait_timeout(timer, end.saturating_duration_since(now)).map(|(guard, _)| guard).ok(),
                None => wake.wait(timer).ok(),
            };
            let Some(guard) = next else {
                log::error!("Timer gesperrt – Timer-Thread beendet");
                return;
            };
            timer = guard;
        }
    });
    if let Err(err) = result {
        log::error!("Timer-Thread: {err}");
    }
}

fn emit(app: &AppHandle, timer: &Timer) {
    if let Err(err) = app.emit("timer-changed", timer.info(Instant::now(), wall_ms())) {
        log::error!("timer-changed senden: {err}");
    }
}

/// Änderung ausführen, allen Docks melden und den Wächter wecken.
fn change(app: &AppHandle, action: impl FnOnce(&mut Timer, Instant)) -> Result<TimerInfo, String> {
    let (lock, wake) = &*TIMER;
    let mut timer = lock.lock().map_err(|_| "Timer gesperrt".to_string())?;
    action(&mut timer, Instant::now());
    emit(app, &timer);
    wake.notify_all();
    Ok(timer.info(Instant::now(), wall_ms()))
}

#[tauri::command]
pub fn get_timer() -> Result<TimerInfo, String> {
    let timer = TIMER.0.lock().map_err(|_| "Timer gesperrt".to_string())?;
    Ok(timer.info(Instant::now(), wall_ms()))
}

/// action: "start" (mit ms), "pause", "resume", "reset", "add" (mit ms).
#[tauri::command]
pub fn timer_action(app: AppHandle, action: String, ms: Option<u64>) -> Result<TimerInfo, String> {
    let ms = ms.unwrap_or(0);
    match action.as_str() {
        "start" => change(&app, |t, now| t.start(ms, now)),
        "pause" => change(&app, |t, now| t.pause(now)),
        "resume" => change(&app, |t, now| t.resume(now)),
        "reset" => change(&app, |t, _| t.reset()),
        "add" => change(&app, |t, now| t.add(ms, now)),
        other => Err(format!("Unbekannte Timer-Aktion: {other}")),
    }
    .inspect_err(|e| log::error!("{e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: u64 = 60_000;

    #[test]
    fn laeuft_pausiert_und_laeuft_weiter() {
        let t0 = Instant::now();
        let mut timer = Timer::default();
        timer.start(5 * MIN, t0);
        let info = timer.info(t0 + Duration::from_secs(60), 1_000);
        assert_eq!(info.remaining_ms, 4 * MIN);
        assert!(info.running);
        assert_eq!(info.ends_at_ms, Some(1_000 + 4 * MIN));

        timer.pause(t0 + Duration::from_secs(60));
        // Pause: Zeit vergeht, Restzeit bleibt
        assert_eq!(timer.info(t0 + Duration::from_secs(600), 0).remaining_ms, 4 * MIN);
        assert_eq!(timer.info(t0, 0).ends_at_ms, None);

        timer.resume(t0 + Duration::from_secs(600));
        assert_eq!(timer.info(t0 + Duration::from_secs(660), 0).remaining_ms, 3 * MIN);
    }

    #[test]
    fn laeuft_ab_und_ist_dann_weg() {
        let t0 = Instant::now();
        let mut timer = Timer::default();
        timer.start(MIN, t0);
        assert_eq!(timer.take_finished(t0 + Duration::from_secs(59)), None);
        assert_eq!(timer.take_finished(t0 + Duration::from_secs(60)), Some(MIN));
        assert_eq!(timer, Timer::default());
        assert_eq!(timer.take_finished(t0 + Duration::from_secs(120)), None);
    }

    #[test]
    fn zeit_dazugeben() {
        let t0 = Instant::now();
        let mut timer = Timer::default();
        timer.add(MIN, t0); // ohne Timer: startet
        assert!(timer.info(t0, 0).running);
        timer.add(MIN, t0);
        let info = timer.info(t0, 0);
        assert_eq!((info.duration_ms, info.remaining_ms), (2 * MIN, 2 * MIN));
        timer.pause(t0);
        timer.add(MIN, t0);
        assert_eq!(timer.info(t0, 0).remaining_ms, 3 * MIN);
    }

    #[test]
    fn grenzen() {
        let t0 = Instant::now();
        let mut timer = Timer::default();
        timer.start(10, t0);
        assert_eq!(timer.info(t0, 0).duration_ms, 1000); // mindestens 1 s
        timer.start(u64::MAX, t0);
        assert_eq!(timer.info(t0, 0).duration_ms, MAX_MS);
        timer.add(MIN, t0);
        assert_eq!(timer.info(t0, 0).remaining_ms, MAX_MS);
        timer.reset();
        timer.resume(t0); // nichts zu tun
        assert!(!timer.info(t0, 0).running);
    }
}
