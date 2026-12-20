use crate::FeedEntryDto;
use domain::models::FeedEntry;

use super::movies::{movie_to_dto, review_to_dto};

pub fn feed_entry_to_dto(e: &FeedEntry) -> FeedEntryDto {
    use domain::models::ReviewSource;
    let actor_url = match e.review().source() {
        ReviewSource::Remote { actor_url } => Some(actor_url.clone()),
        ReviewSource::Local => None,
    };
    FeedEntryDto {
        movie: movie_to_dto(e.movie()),
        review: review_to_dto(e.review()),
        user_id: e.review().user_id().value(),
        user_display_name: e.user_display_name().to_string(),
        is_federated: e.review().is_remote(),
        actor_url,
    }
}

use crate::{
    DiarySummaryResponse, MediumCountDto, MediumTallyDto, PersonFilterDto, SummaryBucketDto,
    SummaryComparisonDto, TallyDto,
};
use domain::{
    errors::DomainError,
    models::{DiaryFilter, DiarySummary, Granularity, MediumTally, Period, PersonFilter, Tally},
    value_objects::WatchMedium,
};

/// A Diary Filter's wire parameters, shared by the diary list and summary.
#[derive(Default)]
pub struct DiaryFilterParams<'a> {
    /// `YYYY-MM-DD`, inclusive.
    pub from: Option<&'a str>,
    pub to: Option<&'a str>,
    /// Comma-separated Watch Mediums.
    pub medium: Option<&'a str>,
    pub genre: Option<&'a str>,
    /// TMDB person id, with `role`.
    pub person: Option<&'a str>,
    pub role: Option<&'a str>,
}

pub fn diary_filter_from_params(p: DiaryFilterParams<'_>) -> Result<DiaryFilter, DomainError> {
    Ok(DiaryFilter::new(
        Period::parse(p.from, p.to)?,
        DiaryFilter::parse_mediums(p.medium.unwrap_or(""))?,
    )
    .with_genre(p.genre.map(str::to_string))
    .with_person(PersonFilter::parse(p.person, p.role)?))
}

fn medium_str(m: Option<WatchMedium>) -> String {
    m.map_or_else(
        || domain::models::UNSPECIFIED.to_string(),
        |m| m.to_string(),
    )
}

fn tally_dto(t: &Tally) -> TallyDto {
    TallyDto {
        watchings: t.watchings,
        distinct_movies: t.distinct_movies,
    }
}

fn medium_tallies(ms: &[MediumTally]) -> Vec<MediumTallyDto> {
    ms.iter()
        .map(|m| MediumTallyDto {
            medium: medium_str(m.medium),
            watchings: m.watchings,
            distinct_movies: m.distinct_movies,
            share: m.share,
        })
        .collect()
}

pub fn diary_summary_to_dto(s: &DiarySummary) -> DiarySummaryResponse {
    DiarySummaryResponse {
        from: s.filter.period.from().map(|d| d.to_string()),
        to: s.filter.period.to().map(|d| d.to_string()),
        mediums: s.filter.mediums.iter().map(|m| medium_str(*m)).collect(),
        genre: s.filter.genre.clone(),
        person: s.filter.person.map(|p| PersonFilterDto {
            tmdb_person_id: p.tmdb_person_id,
            role: p.role.as_str().to_string(),
        }),
        totals: tally_dto(&s.totals),
        by_medium: medium_tallies(&s.by_medium),
        granularity: s.granularity.map(|g| {
            match g {
                Granularity::Day => "day",
                Granularity::Week => "week",
                Granularity::Month => "month",
                Granularity::Year => "year",
            }
            .to_string()
        }),
        series: s
            .series
            .iter()
            .map(|b| SummaryBucketDto {
                start: b.start.to_string(),
                end: b.end.to_string(),
                watchings: b.watchings,
                by_medium: b
                    .by_medium
                    .iter()
                    .map(|c| MediumCountDto {
                        medium: medium_str(c.medium),
                        watchings: c.watchings,
                    })
                    .collect(),
            })
            .collect(),
        comparison: s.comparison.as_ref().and_then(|c| {
            Some(SummaryComparisonDto {
                from: c.period.from()?.to_string(),
                to: c.period.to()?.to_string(),
                totals: tally_dto(&c.totals),
                by_medium: medium_tallies(&c.by_medium),
            })
        }),
    }
}
