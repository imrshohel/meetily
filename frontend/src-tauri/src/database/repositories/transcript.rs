use crate::api::{TranscriptSearchResult, TranscriptSegment};
use crate::database::models::normalize_transcript_source_fields;
use chrono::Utc;
use sqlx::{Connection, Error as SqlxError, SqlitePool};
use tracing::{error, info};
use uuid::Uuid;

pub struct TranscriptsRepository;

impl TranscriptsRepository {
    /// Saves a new meeting and its associated transcript segments.
    /// This function uses a transaction to ensure that either both the meeting
    /// and all its transcripts are saved, or none of them are.
    pub async fn save_transcript(
        pool: &SqlitePool,
        meeting_title: &str,
        transcripts: &[TranscriptSegment],
        folder_path: Option<String>,
    ) -> Result<String, SqlxError> {
        let meeting_id = format!("meeting-{}", Uuid::new_v4());

        let mut conn = pool.acquire().await?;
        let mut transaction = conn.begin().await?;

        let now = Utc::now();

        // 1. Create the new meeting
        let result = sqlx::query(
            "INSERT INTO meetings (id, title, created_at, updated_at, folder_path) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(&meeting_id)
        .bind(meeting_title)
        .bind(now)
        .bind(now)
        .bind(&folder_path)
        .execute(&mut *transaction)
        .await;

        if let Err(e) = result {
            error!("Failed to create meeting '{}': {}", meeting_title, e);
            transaction.rollback().await?;
            return Err(e);
        }

        info!("Successfully created meeting with id: {}", meeting_id);

        // 2. Save each transcript segment with audio timing fields
        for segment in transcripts {
            let transcript_id = format!("transcript-{}", Uuid::new_v4());
            // T017: normalize attribution before persistence so malformed frontend/event input
            // (out-of-enum source, out-of-range/NaN confidence) becomes NULL rather than a CHECK failure.
            let (audio_source, source_confidence) = normalize_transcript_source_fields(
                segment.audio_source.clone(),
                segment.source_confidence,
            );
            let result = sqlx::query(
                "INSERT INTO transcripts (id, meeting_id, transcript, timestamp, audio_start_time, audio_end_time, duration, audio_source, source_confidence)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)"
            )
            .bind(&transcript_id)
            .bind(&meeting_id)
            .bind(&segment.text)
            .bind(&segment.timestamp)
            .bind(segment.audio_start_time)
            .bind(segment.audio_end_time)
            .bind(segment.duration)
            .bind(&audio_source)
            .bind(source_confidence)
            .execute(&mut *transaction)
            .await;

            if let Err(e) = result {
                error!(
                    "Failed to save transcript segment for meeting {}: {}",
                    meeting_id, e
                );
                transaction.rollback().await?;
                return Err(e);
            }
        }

        info!(
            "Successfully saved {} transcript segments for meeting {}",
            transcripts.len(),
            meeting_id
        );

        // Commit the transaction
        transaction.commit().await?;

        Ok(meeting_id)
    }

    /// Searches for a query string within the transcripts.
    /// It returns a list of matching transcripts with context.
    pub async fn search_transcripts(
        pool: &SqlitePool,
        query: &str,
    ) -> Result<Vec<TranscriptSearchResult>, SqlxError> {
        if query.trim().is_empty() {
            return Ok(Vec::new());
        }

        let search_query = format!("%{}%", query.to_lowercase());

        let rows = sqlx::query_as::<_, (String, String, String, String)>(
            "SELECT m.id, m.title, t.transcript, t.timestamp
             FROM meetings m
             JOIN transcripts t ON m.id = t.meeting_id
             WHERE LOWER(t.transcript) LIKE ?",
        )
        .bind(&search_query)
        .fetch_all(pool)
        .await?;

        let results = rows
            .into_iter()
            .map(|(id, title, transcript, timestamp)| {
                let match_context = Self::get_match_context(&transcript, query);
                TranscriptSearchResult {
                    id,
                    title,
                    match_context,
                    timestamp,
                }
            })
            .collect();

        Ok(results)
    }

    /// Helper function to extract a snippet of text around the first match of a query.
    fn get_match_context(transcript: &str, query: &str) -> String {
        let transcript_lower = transcript.to_lowercase();
        let query_lower = query.to_lowercase();

        match transcript_lower.find(&query_lower) {
            Some(match_index) => {
                let start_index = match_index.saturating_sub(100);
                let end_index = (match_index + query.len() + 100).min(transcript.len());

                let mut context = String::new();
                if start_index > 0 {
                    context.push_str("...");
                }
                context.push_str(&transcript[start_index..end_index]);
                if end_index < transcript.len() {
                    context.push_str("...");
                }
                context
            }
            None => transcript.chars().take(200).collect(), // Fallback to the start of the transcript
        }
    }
}

#[cfg(test)]
mod tests {
    //! T016 / T017 — US2 persistence round-trip tests (FR-004, SC-005).
    use super::TranscriptsRepository;
    use crate::api::TranscriptSegment;
    use crate::database::repositories::meeting::MeetingsRepository;
    use sqlx::sqlite::SqliteConnectOptions;
    use sqlx::SqlitePool;

    /// A real, freshly migrated on-disk SQLite pool. Uses a raw filesystem path via
    /// `SqliteConnectOptions` (not a URL string) so it is robust across platforms, incl.
    /// Windows. The returned `TempDir` must be kept alive for the duration of the test.
    async fn migrated_pool() -> (SqlitePool, tempfile::TempDir) {
        let dir = tempfile::tempdir().expect("tempdir");
        let options = SqliteConnectOptions::new()
            .filename(dir.path().join("test.sqlite"))
            .create_if_missing(true);
        let pool = SqlitePool::connect_with(options).await.expect("connect");
        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .expect("run migrations");
        (pool, dir)
    }

    fn segment(
        id: &str,
        start: f64,
        audio_source: Option<String>,
        source_confidence: Option<f64>,
    ) -> TranscriptSegment {
        TranscriptSegment {
            id: id.to_string(),
            text: format!("segment {id}"),
            timestamp: "00:00:00".to_string(),
            audio_start_time: Some(start),
            audio_end_time: Some(start + 1.0),
            duration: Some(1.0),
            audio_source,
            source_confidence,
        }
    }

    #[tokio::test]
    async fn round_trips_audio_source_and_confidence_including_null() {
        let (pool, _dir) = migrated_pool().await;

        let segments = vec![
            segment("a", 0.0, Some("microphone".to_string()), Some(0.75)),
            segment("b", 1.0, Some("system".to_string()), Some(0.5)),
            // Imported / attribution-off segment persists as NULL (SC-005).
            segment("c", 2.0, None, None),
        ];

        let meeting_id = TranscriptsRepository::save_transcript(&pool, "Round Trip", &segments, None)
            .await
            .expect("save");

        // Reload ordered by audio_start_time ASC (a, b, c).
        let (reloaded, total) =
            MeetingsRepository::get_meeting_transcripts_paginated(&pool, &meeting_id, 100, 0)
                .await
                .expect("reload");

        assert_eq!(total, 3);
        assert_eq!(reloaded.len(), 3);

        assert_eq!(reloaded[0].audio_source.as_deref(), Some("microphone"));
        assert_eq!(reloaded[0].source_confidence, Some(0.75));
        assert_eq!(reloaded[1].audio_source.as_deref(), Some("system"));
        assert_eq!(reloaded[1].source_confidence, Some(0.5));
        assert_eq!(reloaded[2].audio_source, None);
        assert_eq!(reloaded[2].source_confidence, None);
    }

    #[tokio::test]
    async fn pre_feature_rows_stay_null() {
        let (pool, _dir) = migrated_pool().await;

        // Create a meeting with one labelled segment via the normal path...
        let meeting_id = TranscriptsRepository::save_transcript(
            &pool,
            "Legacy",
            &[segment("labelled", 0.0, Some("microphone".to_string()), Some(0.8))],
            None,
        )
        .await
        .expect("save");

        // ...then insert a pre-feature transcript row (the old 7-column list, no attribution
        // columns) — i.e. a row produced before this feature or by an importer. It must load
        // as NULL, never back-filled (SC-005).
        sqlx::query(
            "INSERT INTO transcripts (id, meeting_id, transcript, timestamp, audio_start_time, audio_end_time, duration)
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind("transcript-legacy")
        .bind(&meeting_id)
        .bind("old text")
        .bind("00:00:00")
        .bind(2.0_f64)
        .bind(3.0_f64)
        .bind(1.0_f64)
        .execute(&pool)
        .await
        .expect("insert legacy transcript");

        let (reloaded, _total) =
            MeetingsRepository::get_meeting_transcripts_paginated(&pool, &meeting_id, 100, 0)
                .await
                .expect("reload");

        assert_eq!(reloaded.len(), 2);
        let legacy = reloaded
            .iter()
            .find(|t| t.id == "transcript-legacy")
            .expect("legacy row present");
        assert_eq!(legacy.audio_source, None, "SC-005: no back-fill");
        assert_eq!(legacy.source_confidence, None);
    }
}
