//! Migration V42: whether a review was made with its item's hint opened (STORY-0326, DEC-0097).

/// Adds the `hinted` flag of a review. Existing reviews have no hint and stay unhinted (the default is 0).
pub(crate) const V42: &str = "
ALTER TABLE review ADD COLUMN hinted INTEGER NOT NULL DEFAULT 0 CHECK (hinted IN (0, 1));
";
