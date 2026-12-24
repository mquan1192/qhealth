//! Light by day, dark by night: the site's theme follows sunrise and sunset in
//! Ho Chi Minh City. The place is fixed, so nobody is asked for a location and
//! no outside service is needed; elsewhere in Vietnam it is some tens of
//! minutes off, which is fine for a colour scheme. Vietnam has one time zone
//! and no daylight saving.

use std::f64::consts::TAU;
use std::time::{SystemTime, UNIX_EPOCH};

const LATITUDE: f64 = 10.7769;
const LONGITUDE: f64 = 106.7009;
const VN_OFFSET: i64 = 7 * 3600;
const DAY: i64 = 86_400;
/// Days from the Unix epoch to 2000-01-01, where the sunrise equation starts.
const DAYS_TO_J2000: i64 = 10_957;

/// Sunrise and sunset of one day, in minutes after midnight in Vietnam.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sun {
    pub rise: i64,
    pub set: i64,
}

impl Sun {
    /// The sunrise equation, within a few minutes of NOAA's tables.
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    pub fn on(unix: i64) -> Self {
        let day = (unix + VN_OFFSET).div_euclid(DAY);
        let noon = (day - DAYS_TO_J2000) as f64 - LONGITUDE / 360.0;
        let anomaly = (357.5291 + 0.985_600_28 * noon).to_radians();
        let center =
            1.9148 * anomaly.sin() + 0.02 * (2.0 * anomaly).sin() + 0.0003 * (3.0 * anomaly).sin();
        let ecliptic = anomaly + (center + 282.9372).to_radians();
        // Days after 12:00 UTC of the calendar day in Vietnam.
        let transit = 0.0053 * anomaly.sin() - 0.0069 * (2.0 * ecliptic).sin() - LONGITUDE / 360.0;
        let declination = (ecliptic.sin() * 23.4397_f64.to_radians().sin()).asin();
        let lat = LATITUDE.to_radians();
        let half = (((-0.833_f64).to_radians().sin() - lat.sin() * declination.sin())
            / (lat.cos() * declination.cos()))
        .acos()
            / TAU;
        // 12:00 UTC is 19:00 in Vietnam.
        let minutes = |t: f64| (19.0 * 60.0 + t * 1440.0).round() as i64;
        Self {
            rise: minutes(transit - half),
            set: minutes(transit + half),
        }
    }

    pub fn theme(self, unix: i64) -> &'static str {
        let minute = (unix + VN_OFFSET).rem_euclid(DAY) / 60;
        if (self.rise..self.set).contains(&minute) {
            "light"
        } else {
            "dark"
        }
    }
}

/// The server's clock, in seconds since the Unix epoch.
pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2026-12-21 00:00 in Vietnam.
    const MIDNIGHT: i64 = 1_797_786_000;

    /// Ho Chi Minh City by NOAA's formulas, the same dates as the test in
    /// the owner's other site.
    #[test]
    fn matches_noaa_within_four_minutes() {
        for (days, rise, set) in [
            (0, 6 * 60 + 6, 17 * 60 + 36),     // 2026-12-21
            (-51, 5 * 60 + 44, 17 * 60 + 29),  // 2026-10-31
            (-183, 5 * 60 + 32, 18 * 60 + 18), // 2026-06-21
            (-276, 5 * 60 + 57, 18 * 60 + 4),  // 2026-03-20
        ] {
            for hour in [0, 12, 23] {
                let sun = Sun::on(MIDNIGHT + days * DAY + hour * 3600);
                assert!((sun.rise - rise).abs() <= 4, "{days}: {sun:?}");
                assert!((sun.set - set).abs() <= 4, "{days}: {sun:?}");
            }
        }
    }

    #[test]
    fn light_from_sunrise_to_sunset() {
        let sun = Sun::on(MIDNIGHT);
        let (rise, set) = (MIDNIGHT + sun.rise * 60, MIDNIGHT + sun.set * 60);
        for (at, theme) in [
            (MIDNIGHT, "dark"),
            (rise - 1, "dark"),
            (rise, "light"),
            (set - 1, "light"),
            (set, "dark"),
            (MIDNIGHT + DAY - 1, "dark"),
        ] {
            assert_eq!(sun.theme(at), theme, "{at}");
        }
    }
}
