// Bounds struct for AABB collision detection
// Used for all game entities: player, enemies, towers, projectiles, workshop

/// Axis-Aligned Bounding Box for collision detection
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Bounds {
    /// Create a new Bounds instance
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self { x, y, width, height }
    }

    /// Check if this bounds intersects with another bounds (AABB collision)
    /// Returns true if the two rectangles overlap
    pub fn intersects(&self, other: &Bounds) -> bool {
        self.x < other.x + other.width
            && self.x + self.width > other.x
            && self.y < other.y + other.height
            && self.y + self.height > other.y
    }

    /// Check if a point is contained within this bounds
    pub fn contains_point(&self, px: f32, py: f32) -> bool {
        px >= self.x
            && px <= self.x + self.width
            && py >= self.y
            && py <= self.y + self.height
    }

    /// Calculate the center-to-center distance to another bounds
    pub fn distance_to(&self, other: &Bounds) -> f32 {
        let self_center_x = self.x + self.width / 2.0;
        let self_center_y = self.y + self.height / 2.0;
        let other_center_x = other.x + other.width / 2.0;
        let other_center_y = other.y + other.height / 2.0;

        let dx = self_center_x - other_center_x;
        let dy = self_center_y - other_center_y;

        (dx * dx + dy * dy).sqrt()
    }

    /// Get the center X coordinate
    pub fn center_x(&self) -> f32 {
        self.x + self.width / 2.0
    }

    /// Get the center Y coordinate
    pub fn center_y(&self) -> f32 {
        self.y + self.height / 2.0
    }

    /// Get the right edge X coordinate
    pub fn right(&self) -> f32 {
        self.x + self.width
    }

    /// Get the bottom edge Y coordinate
    pub fn bottom(&self) -> f32 {
        self.y + self.height
    }

    /// Check if this bounds is within a certain distance of screen edges
    /// Used for tower placement validation (16px from edge)
    pub fn is_near_screen_edge(&self, screen_width: f32, screen_height: f32, margin: f32) -> bool {
        self.x < margin
            || self.y < margin
            || self.right() > screen_width - margin
            || self.bottom() > screen_height - margin
    }
}

impl Default for Bounds {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            width: 16.0,
            height: 16.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bounds_new() {
        let bounds = Bounds::new(10.0, 20.0, 30.0, 40.0);
        assert_eq!(bounds.x, 10.0);
        assert_eq!(bounds.y, 20.0);
        assert_eq!(bounds.width, 30.0);
        assert_eq!(bounds.height, 40.0);
    }

    #[test]
    fn test_bounds_intersects_overlapping() {
        let a = Bounds::new(0.0, 0.0, 10.0, 10.0);
        let b = Bounds::new(5.0, 5.0, 10.0, 10.0);
        assert!(a.intersects(&b));
        assert!(b.intersects(&a));
    }

    #[test]
    fn test_bounds_intersects_not_overlapping() {
        let a = Bounds::new(0.0, 0.0, 10.0, 10.0);
        let b = Bounds::new(20.0, 20.0, 10.0, 10.0);
        assert!(!a.intersects(&b));
        assert!(!b.intersects(&a));
    }

    #[test]
    fn test_bounds_intersects_touching_edges() {
        // Touching edges should NOT intersect (exclusive boundary)
        let a = Bounds::new(0.0, 0.0, 10.0, 10.0);
        let b = Bounds::new(10.0, 0.0, 10.0, 10.0);
        assert!(!a.intersects(&b));
    }

    #[test]
    fn test_bounds_contains_point_inside() {
        let bounds = Bounds::new(0.0, 0.0, 10.0, 10.0);
        assert!(bounds.contains_point(5.0, 5.0));
    }

    #[test]
    fn test_bounds_contains_point_on_edge() {
        let bounds = Bounds::new(0.0, 0.0, 10.0, 10.0);
        assert!(bounds.contains_point(0.0, 0.0));
        assert!(bounds.contains_point(10.0, 10.0));
    }

    #[test]
    fn test_bounds_contains_point_outside() {
        let bounds = Bounds::new(0.0, 0.0, 10.0, 10.0);
        assert!(!bounds.contains_point(15.0, 15.0));
        assert!(!bounds.contains_point(-1.0, 5.0));
    }

    #[test]
    fn test_bounds_distance_to_same_position() {
        let a = Bounds::new(0.0, 0.0, 10.0, 10.0);
        let b = Bounds::new(0.0, 0.0, 10.0, 10.0);
        assert_eq!(a.distance_to(&b), 0.0);
    }

    #[test]
    fn test_bounds_distance_to_horizontal() {
        let a = Bounds::new(0.0, 0.0, 10.0, 10.0);
        let b = Bounds::new(20.0, 0.0, 10.0, 10.0);
        // Centers are at (5, 5) and (25, 5), distance = 20
        assert_eq!(a.distance_to(&b), 20.0);
    }

    #[test]
    fn test_bounds_center() {
        let bounds = Bounds::new(10.0, 20.0, 30.0, 40.0);
        assert_eq!(bounds.center_x(), 25.0);
        assert_eq!(bounds.center_y(), 40.0);
    }

    #[test]
    fn test_bounds_is_near_screen_edge() {
        let screen_width = 320.0;
        let screen_height = 240.0;
        let margin = 16.0;

        // Near left edge
        let near_left = Bounds::new(5.0, 100.0, 20.0, 20.0);
        assert!(near_left.is_near_screen_edge(screen_width, screen_height, margin));

        // Near top edge
        let near_top = Bounds::new(100.0, 5.0, 20.0, 20.0);
        assert!(near_top.is_near_screen_edge(screen_width, screen_height, margin));

        // Near right edge
        let near_right = Bounds::new(295.0, 100.0, 20.0, 20.0);
        assert!(near_right.is_near_screen_edge(screen_width, screen_height, margin));

        // Near bottom edge
        let near_bottom = Bounds::new(100.0, 220.0, 20.0, 20.0);
        assert!(near_bottom.is_near_screen_edge(screen_width, screen_height, margin));

        // In the middle (not near any edge)
        let middle = Bounds::new(100.0, 100.0, 20.0, 20.0);
        assert!(!middle.is_near_screen_edge(screen_width, screen_height, margin));
    }
}
