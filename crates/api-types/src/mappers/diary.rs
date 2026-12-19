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
    DiarySummaryResponse, MediumCountDto, MediumTallyDto, SummaryBucketDto, SummaryComparisonDto,
    TallyDto,
};
use domain::{
    errors::DomainError,
    models::{DiaryFilter, DiarySummary, Granularity, MediumTally, Period, Tally},
    value_objects::WatchMedium,
};

/// Builds a Diary Filter from wire parameters (`YYYY-MM-DD` bounds and a
/// comma-separated medium list).
pub fn diary_filter_from_params(
    from: Option<&str>,
    to: Option<&str>,
    medium: Option<&str>,
) -> Result<DiaryFilter, DomainError> {
    Ok(DiaryFilter::new(
        Period::parse(from, to)?,
        DiaryFilter::parse_mediums(medium.unwrap_or(""))?,
    ))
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
