use crate::{
    command::{crf_search::Sample, sample_encode::ScoreKind},
    float::TerseF32,
};
use std::fmt;

#[derive(Debug)]
pub enum Error {
    NoGoodCrf {
        last: Sample,
        reason: NoGoodCrfReason,
    },
    Other(anyhow::Error),
}

/// Why no crf satisfied the min score & max encoded percent.
#[derive(Debug, Clone, Copy)]
pub enum NoGoodCrfReason {
    /// No crf meets both the min score & max encoded percent.
    TooLarge {
        min_score: f32,
        max_encoded_percent: f32,
    },
    /// The highest quality crf in the search range is under the min score.
    LowScore { min_score: f32 },
}

impl Error {
    pub fn ensure_other(condition: bool, reason: &'static str) -> Result<(), Self> {
        if !condition {
            return Err(Self::Other(anyhow::anyhow!(reason)));
        }
        Ok(())
    }

    pub fn ensure_or_no_good_crf(
        condition: bool,
        last: &Sample,
        reason: NoGoodCrfReason,
    ) -> Result<(), Self> {
        if !condition {
            return Err(Self::NoGoodCrf {
                last: last.clone(),
                reason,
            });
        }
        Ok(())
    }
}

impl From<anyhow::Error> for Error {
    fn from(err: anyhow::Error) -> Self {
        Self::Other(err)
    }
}

impl From<tokio::task::JoinError> for Error {
    fn from(err: tokio::task::JoinError) -> Self {
        Self::Other(err.into())
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoGoodCrf { last, reason } => {
                let min_arg = match last.enc.single_score_kind() {
                    ScoreKind::Vmaf => "--min-vmaf",
                    ScoreKind::Xpsnr => "--min-xpsnr",
                };
                match reason {
                    NoGoodCrfReason::TooLarge {
                        min_score,
                        max_encoded_percent,
                    } => write!(
                        f,
                        "Failed to find a suitable crf: no crf in the search range meets both \
                         {min_arg} {min_score} and --max-encoded-percent {max_encoded_percent}"
                    ),
                    NoGoodCrfReason::LowScore { min_score } => write!(
                        f,
                        "Failed to find a suitable crf: {min_arg} {min_score} is not reached \
                         even at crf {}, the highest quality crf in the search range",
                        TerseF32(last.crf)
                    ),
                }
            }
            Self::Other(err) => err.fmt(f),
        }
    }
}

impl std::error::Error for Error {}
