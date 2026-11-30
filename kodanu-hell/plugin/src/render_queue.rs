use crate::RenderItem;

use {clama::Resource, std::slice::Iter};

#[derive(Resource, Default)]
pub struct RenderQueue {
    items: Vec<RenderItem>,
}

impl RenderQueue {
    #[inline]
    pub fn push(&mut self, item: RenderItem) {
        self.items.push(item);
    }

    #[inline]
    pub fn iter(&self) -> Iter<'_, RenderItem> {
        self.items.iter()
    }

    #[inline]
    pub fn clear(&mut self) {
        self.items.clear();
    }
}
