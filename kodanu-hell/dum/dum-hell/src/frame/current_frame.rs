use crate::RawFrame;

#[derive(Debug)]
pub enum CurrentFrame<'f> {
    Acquired {
        frame: RawFrame<'f>,
        suboptimal: bool,
    },
    Validation,
    Timeout,
    Outdated,
    Occluded,
    Lost,
}

impl<'f> CurrentFrame<'f> {
    #[inline]
    pub fn is_suboptimal(&self) -> bool {
        matches!(
            self,
            Self::Acquired {
                suboptimal: true,
                ..
            }
        )
    }

    #[inline]
    pub fn take(self) -> Option<RawFrame<'f>> {
        match self {
            Self::Acquired { frame, .. } => Some(frame),
            _ => None,
        }
    }
}
