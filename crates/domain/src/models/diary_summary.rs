//! Diary Filter and Diary Summary (see CONTEXT.md, ADR-0018).

use chrono::{Duration, Months, NaiveDate};
use uuid::Uuid;

use crate::{errors::DomainError, value_objects::WatchMedium};

/// An inclusive span of calendar days a Review's watched date falls in.
/// Either end may be open; with neither it covers all time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Period {
    from: Option<NaiveDate>,
    to: Option<NaiveDate>,
}

impl Period {
    pub fn new(from: Option<NaiveDate>, to: Option<NaiveDate>) -> Result<Self, DomainError> {
        if let (Some(f), Some(t)) = (from, to)
            && f > t
        {
            return Err(DomainError::ValidationError(format!(
                "period starts ({f}) after it ends ({t})"
            )));
        }
        Ok(Self { from, to })
    }

    /// Builds a Period from `YYYY-MM-DD` bounds.
    pub fn parse(from: Option<&str>, to: Option<&str>) -> Result<Self, DomainError> {
        let day = |s: &str| {
            NaiveDate::parse_from_str(s, "%Y-%m-%d").map_err(|_| {
                DomainError::ValidationError(format!("invalid date '{s}'; expected YYYY-MM-DD"))
            })
        };
        Self::new(from.map(day).transpose()?, to.map(day).transpose()?)
    }

    pub fn all_time() -> Self {
        Self::default()
    }

    pub fn from(&self) -> Option<NaiveDate> {
        self.from
    }

    pub fn to(&self) -> Option<NaiveDate> {
        self.to
    }

    /// The earlier Period a Diary Summary compares against (ADR-0018): the same
    /// dates a year earlier for Periods of a year or less, otherwise the
    /// equal-length window just before. Open-ended Periods have none.
    pub fn comparison(&self) -> Option<Period> {
        let (from, to) = (self.from?, self.to?);
        let year_later = from.checked_add_months(Months::new(12))?;
        let (prev_from, prev_to) = if to < year_later {
            (
                from.checked_sub_months(Months::new(12))?,
                to.checked_sub_months(Months::new(12))?,
            )
        } else {
            let length = (to - from).num_days() + 1;
            (from - Duration::days(length), from - Duration::days(1))
        };
        Some(Period {
            from: Some(prev_from),
            to: Some(prev_to),
        })
    }
}

/// Wire token for a Review without a Watch Medium.
pub const UNSPECIFIED: &str = "unspecified";

/// The part a Person played in a movie, as a Diary Filter narrows by it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PersonRole {
    Director,
    Cast,
}

impl PersonRole {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Director => "director",
            Self::Cast => "cast",
        }
    }
}

/// One person (by TMDB person id) in one role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PersonFilter {
    pub tmdb_person_id: u64,
    pub role: PersonRole,
}

impl PersonFilter {
    /// Builds the optional person criterion; an id and a role come together
    /// or not at all.
    pub fn parse(person: Option<&str>, role: Option<&str>) -> Result<Option<Self>, DomainError> {
        let invalid = |m: String| Err(DomainError::ValidationError(m));
        let (person, role) = match (person, role) {
            (None, None) => return Ok(None),
            (Some(p), Some(r)) => (p, r),
            _ => return invalid("person and role must be given together".into()),
        };
        let Ok(tmdb_person_id) = person.trim().parse() else {
            return invalid(format!("invalid person id '{person}'"));
        };
        let role = match role.trim() {
            "director" => PersonRole::Director,
            "cast" => PersonRole::Cast,
            other => return invalid(format!("unknown role '{other}'; expected director or cast")),
        };
        Ok(Some(Self {
            tmdb_person_id,
            role,
        }))
    }
}

/// A Period plus a set of Watch Mediums, optionally narrowed to one genre and
/// one Person in a role. `None` in `mediums` stands for Unspecified; no
/// mediums chosen means every medium.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DiaryFilter {
    pub period: Period,
    pub mediums: Vec<Option<WatchMedium>>,
    pub genre: Option<String>,
    pub person: Option<PersonFilter>,
}

impl DiaryFilter {
    pub fn new(period: Period, mut mediums: Vec<Option<WatchMedium>>) -> Self {
        let mut seen = Vec::with_capacity(mediums.len());
        mediums.retain(|m| {
            let fresh = !seen.contains(m);
            seen.push(*m);
            fresh
        });
        Self {
            period,
            mediums,
            ..Self::default()
        }
    }

    pub fn with_genre(self, genre: Option<String>) -> Self {
        let genre = genre
            .map(|g| g.trim().to_string())
            .filter(|g| !g.is_empty());
        Self { genre, ..self }
    }

    pub fn with_person(self, person: Option<PersonFilter>) -> Self {
        Self { person, ..self }
    }

    /// Parses a comma-separated medium list; `unspecified` stands for Reviews
    /// that record no Watch Medium.
    pub fn parse_mediums(list: &str) -> Result<Vec<Option<WatchMedium>>, DomainError> {
        list.split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| match s {
                UNSPECIFIED => Ok(None),
                other => other.parse().map(Some),
            })
            .collect()
    }

    pub fn with_period(&self, period: Period) -> Self {
        Self {
            period,
            ..self.clone()
        }
    }

    /// The mediums a summary breaks down by: the chosen ones, or every medium
    /// followed by Unspecified.
    pub fn breakdown_mediums(&self) -> Vec<Option<WatchMedium>> {
        if self.mediums.is_empty() {
            WatchMedium::ALL
                .iter()
                .copied()
                .map(Some)
                .chain(std::iter::once(None))
                .collect()
        } else {
            self.mediums.clone()
        }
    }
}

/// One watching as the Diary Summary needs it.
#[derive(Clone, Debug)]
pub struct SummaryRow {
    pub movie_id: Uuid,
    pub watched_on: NaiveDate,
    pub medium: Option<WatchMedium>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub watchings: u32,
    pub distinct_movies: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MediumTally {
    pub medium: Option<WatchMedium>,
    pub watchings: u32,
    pub distinct_movies: u32,
    /// Fraction (0..=1) of all watchings in the Period.
    pub share: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Granularity {
    Day,
    Week,
    Month,
    Year,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MediumCount {
    pub medium: Option<WatchMedium>,
    pub watchings: u32,
}

/// One chart bucket, trimmed to the Period's edges.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SummaryBucket {
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub watchings: u32,
    pub by_medium: Vec<MediumCount>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SummaryComparison {
    pub period: Period,
    pub totals: Tally,
    pub by_medium: Vec<MediumTally>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DiarySummary {
    pub filter: DiaryFilter,
    pub totals: Tally,
    pub by_medium: Vec<MediumTally>,
    /// `None` only when the Period is open-ended and there is nothing to span.
    pub granularity: Option<Granularity>,
    pub series: Vec<SummaryBucket>,
    pub comparison: Option<SummaryComparison>,
}
