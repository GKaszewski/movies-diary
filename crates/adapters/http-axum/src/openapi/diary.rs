use api_types::{
    ActivityFeedResponse, DiaryEntryDto, DiaryResponse, DiarySummaryResponse, FeedEntryDto,
    LogReviewRequest, LogReviewResponse, MediumCountDto, MediumTallyDto, PersonFilterDto,
    ReviewDto, SummaryBucketDto, SummaryComparisonDto, TallyDto,
};
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::api::diary::get_diary,
        crate::api::diary::get_diary_summary,
        crate::api::diary::post_review,
        crate::api::diary::delete_review,
        crate::api::diary::export_diary,
        crate::api::diary::get_activity_feed,
    ),
    components(schemas(
        DiaryResponse,
        DiaryEntryDto,
        DiarySummaryResponse,
        TallyDto,
        MediumTallyDto,
        MediumCountDto,
        SummaryBucketDto,
        SummaryComparisonDto,
        PersonFilterDto,
        ReviewDto,
        LogReviewRequest,
        LogReviewResponse,
        ActivityFeedResponse,
        FeedEntryDto,
    ))
)]
pub struct DiaryDoc;
