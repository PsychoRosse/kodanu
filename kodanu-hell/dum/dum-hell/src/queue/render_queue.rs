use crate::RenderItem;

#[derive(clama::Resource, Default)]
pub struct RenderQueue {
    items: Vec<RenderItem>,
}

impl RenderQueue {
    #[inline]
    pub fn push(&mut self, item: RenderItem) {
        self.items.push(item);
    }

    #[inline]
    #[must_use]
    pub fn iter(&self) -> std::slice::Iter<'_, RenderItem> {
        self.items.iter()
    }

    #[inline]
    pub fn clear(&mut self) {
        self.items.clear();
    }
}
