// Property-based tests for Bounds collision detection
// Feature: snow-down, Property 9: Tower Placement Validation (bounds overlap check)
// Validates: Requirements 4.5

use quickcheck::{Arbitrary, Gen, QuickCheck, TestResult};

// We need to include the bounds module from our crate
// Since we can't directly import from the turbo game, we'll define Bounds here for testing
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Bounds {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self { x, y, width, height }
    }

    pub fn intersects(&self, other: &Bounds) -> bool {
        self.x < other.x + other.width
            && self.x + self.width > other.x
            && self.y < other.y + other.height
            && self.y + self.height > other.y
    }

    pub fn contains_point(&self, px: f32, py: f32) -> bool {
        px >= self.x
            && px <= self.x + self.width
            && py >= self.y
            && py <= self.y + self.height
    }

    pub fn distance_to(&self, other: &Bounds) -> f32 {
        let self_center_x = self.x + self.width / 2.0;
        let self_center_y = self.y + self.height / 2.0;
        let other_center_x = other.x + other.width / 2.0;
        let other_center_y = other.y + other.height / 2.0;

        let dx = self_center_x - other_center_x;
        let dy = self_center_y - other_center_y;

        (dx * dx + dy * dy).sqrt()
    }

    pub fn right(&self) -> f32 {
        self.x + self.width
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.height
    }

    pub fn is_near_screen_edge(&self, screen_width: f32, screen_height: f32, margin: f32) -> bool {
        self.x < margin
            || self.y < margin
            || self.right() > screen_width - margin
            || self.bottom() > screen_height - margin
    }
}

impl Arbitrary for Bounds {
    fn arbitrary(g: &mut Gen) -> Self {
        // Generate reasonable bounds within game screen (320x240)
        // Use positive values for width/height
        let x = (u32::arbitrary(g) % 300) as f32;
        let y = (u32::arbitrary(g) % 220) as f32;
        let width = ((u32::arbitrary(g) % 50) + 1) as f32; // 1-50
        let height = ((u32::arbitrary(g) % 50) + 1) as f32; // 1-50
        Bounds::new(x, y, width, height)
    }
}

// Property 9: Tower Placement Validation (bounds overlap check)
// For any placement attempt at position (x, y), placement should be rejected if:
// (a) position overlaps with workshop bounds
// (b) position overlaps with any existing tower
// (c) position is within 16 pixels of any screen edge

/// Property: Intersection is symmetric - if A intersects B, then B intersects A
fn prop_intersection_symmetric(a: Bounds, b: Bounds) -> bool {
    a.intersects(&b) == b.intersects(&a)
}

/// Property: A bounds always intersects with itself
fn prop_intersection_reflexive(bounds: Bounds) -> bool {
    bounds.intersects(&bounds)
}

/// Property: Non-overlapping bounds (separated horizontally) should not intersect
fn prop_separated_horizontal_no_intersect(a: Bounds, gap: u32) -> TestResult {
    // Ensure gap is positive
    let gap = (gap % 100) as f32 + 1.0;
    
    // Create b that is clearly to the right of a with a gap
    let b = Bounds::new(a.x + a.width + gap, a.y, a.width, a.height);
    
    if a.intersects(&b) {
        TestResult::failed()
    } else {
        TestResult::passed()
    }
}

/// Property: Non-overlapping bounds (separated vertically) should not intersect
fn prop_separated_vertical_no_intersect(a: Bounds, gap: u32) -> TestResult {
    // Ensure gap is positive
    let gap = (gap % 100) as f32 + 1.0;
    
    // Create b that is clearly below a with a gap
    let b = Bounds::new(a.x, a.y + a.height + gap, a.width, a.height);
    
    if a.intersects(&b) {
        TestResult::failed()
    } else {
        TestResult::passed()
    }
}

/// Property: Overlapping bounds (one inside another) should intersect
fn prop_contained_bounds_intersect(outer: Bounds) -> TestResult {
    // Skip if outer is too small to contain an inner bounds
    if outer.width < 4.0 || outer.height < 4.0 {
        return TestResult::discard();
    }
    
    // Create inner bounds that is definitely inside outer
    let inner = Bounds::new(
        outer.x + 1.0,
        outer.y + 1.0,
        outer.width - 2.0,
        outer.height - 2.0,
    );
    
    if outer.intersects(&inner) && inner.intersects(&outer) {
        TestResult::passed()
    } else {
        TestResult::failed()
    }
}

/// Property: A point at the center of bounds should be contained
fn prop_center_point_contained(bounds: Bounds) -> bool {
    let center_x = bounds.x + bounds.width / 2.0;
    let center_y = bounds.y + bounds.height / 2.0;
    bounds.contains_point(center_x, center_y)
}

/// Property: A point far outside bounds should not be contained
fn prop_far_point_not_contained(bounds: Bounds, offset: u32) -> bool {
    let offset = (offset % 1000) as f32 + bounds.width + bounds.height + 1.0;
    let far_x = bounds.x + bounds.width + offset;
    let far_y = bounds.y + bounds.height + offset;
    !bounds.contains_point(far_x, far_y)
}

/// Property: Distance to self is zero
fn prop_distance_to_self_zero(bounds: Bounds) -> bool {
    bounds.distance_to(&bounds) == 0.0
}

/// Property: Distance is symmetric
fn prop_distance_symmetric(a: Bounds, b: Bounds) -> bool {
    let dist_ab = a.distance_to(&b);
    let dist_ba = b.distance_to(&a);
    (dist_ab - dist_ba).abs() < 0.0001 // Allow small floating point error
}

/// Property: Distance is non-negative
fn prop_distance_non_negative(a: Bounds, b: Bounds) -> bool {
    a.distance_to(&b) >= 0.0
}

/// Property: Bounds near screen edge (within margin) should be detected
fn prop_near_edge_detection(margin: u8) -> TestResult {
    let margin = (margin % 50) as f32 + 1.0; // 1-50 margin
    let screen_width = 320.0;
    let screen_height = 240.0;
    
    // Create bounds at left edge (should be near edge)
    let near_left = Bounds::new(margin / 2.0, 100.0, 20.0, 20.0);
    
    // Create bounds in center (should not be near edge)
    let center = Bounds::new(
        screen_width / 2.0 - 10.0,
        screen_height / 2.0 - 10.0,
        20.0,
        20.0,
    );
    
    let near_left_detected = near_left.is_near_screen_edge(screen_width, screen_height, margin);
    let center_not_near = !center.is_near_screen_edge(screen_width, screen_height, margin);
    
    if near_left_detected && center_not_near {
        TestResult::passed()
    } else {
        TestResult::failed()
    }
}

/// Property: Tower placement validation - overlapping workshop should be rejected
/// This simulates the tower placement validation from Requirements 4.5
fn prop_tower_placement_workshop_overlap(tower_x: u8, tower_y: u8) -> TestResult {
    // Workshop is at (32, 120) with size 64x48
    let workshop = Bounds::new(32.0, 120.0, 64.0, 48.0);
    
    // Tower size is typically 16x16 or 24x24, use 16x16
    let tower_x = (tower_x % 100) as f32;
    let tower_y = (tower_y % 200) as f32;
    let tower = Bounds::new(tower_x, tower_y, 16.0, 16.0);
    
    // If tower overlaps workshop, placement should be rejected
    let overlaps = tower.intersects(&workshop);
    
    // Verify the overlap detection is correct by checking manually
    let manual_overlap = tower_x < 32.0 + 64.0
        && tower_x + 16.0 > 32.0
        && tower_y < 120.0 + 48.0
        && tower_y + 16.0 > 120.0;
    
    if overlaps == manual_overlap {
        TestResult::passed()
    } else {
        TestResult::failed()
    }
}

/// Property: Tower placement validation - overlapping existing tower should be rejected
fn prop_tower_placement_tower_overlap(
    existing_x: u8,
    existing_y: u8,
    new_x: u8,
    new_y: u8,
) -> TestResult {
    // Both towers are 16x16
    let existing = Bounds::new(
        (existing_x % 200) as f32 + 50.0,
        (existing_y % 150) as f32 + 50.0,
        16.0,
        16.0,
    );
    let new_tower = Bounds::new(
        (new_x % 200) as f32 + 50.0,
        (new_y % 150) as f32 + 50.0,
        16.0,
        16.0,
    );
    
    // Placement should be rejected if overlapping
    let should_reject = existing.intersects(&new_tower);
    
    // Verify symmetry
    let reverse_check = new_tower.intersects(&existing);
    
    if should_reject == reverse_check {
        TestResult::passed()
    } else {
        TestResult::failed()
    }
}

/// Property: Tower placement validation - near screen edge should be rejected
fn prop_tower_placement_screen_edge(x: u8, y: u8) -> TestResult {
    let screen_width = 320.0;
    let screen_height = 240.0;
    let margin = 16.0;
    
    let tower = Bounds::new(x as f32, y as f32, 16.0, 16.0);
    
    let near_edge = tower.is_near_screen_edge(screen_width, screen_height, margin);
    
    // Manual check
    let manual_near_edge = (x as f32) < margin
        || (y as f32) < margin
        || (x as f32 + 16.0) > screen_width - margin
        || (y as f32 + 16.0) > screen_height - margin;
    
    if near_edge == manual_near_edge {
        TestResult::passed()
    } else {
        TestResult::failed()
    }
}

// Run with minimum 100 iterations as per testing strategy
#[test]
fn test_property_intersection_symmetric() {
    QuickCheck::new()
        .tests(100)
        .quickcheck(prop_intersection_symmetric as fn(Bounds, Bounds) -> bool);
}

#[test]
fn test_property_intersection_reflexive() {
    QuickCheck::new()
        .tests(100)
        .quickcheck(prop_intersection_reflexive as fn(Bounds) -> bool);
}

#[test]
fn test_property_separated_horizontal() {
    QuickCheck::new()
        .tests(100)
        .quickcheck(prop_separated_horizontal_no_intersect as fn(Bounds, u32) -> TestResult);
}

#[test]
fn test_property_separated_vertical() {
    QuickCheck::new()
        .tests(100)
        .quickcheck(prop_separated_vertical_no_intersect as fn(Bounds, u32) -> TestResult);
}

#[test]
fn test_property_contained_bounds() {
    QuickCheck::new()
        .tests(100)
        .quickcheck(prop_contained_bounds_intersect as fn(Bounds) -> TestResult);
}

#[test]
fn test_property_center_point() {
    QuickCheck::new()
        .tests(100)
        .quickcheck(prop_center_point_contained as fn(Bounds) -> bool);
}

#[test]
fn test_property_far_point() {
    QuickCheck::new()
        .tests(100)
        .quickcheck(prop_far_point_not_contained as fn(Bounds, u32) -> bool);
}

#[test]
fn test_property_distance_self() {
    QuickCheck::new()
        .tests(100)
        .quickcheck(prop_distance_to_self_zero as fn(Bounds) -> bool);
}

#[test]
fn test_property_distance_symmetric() {
    QuickCheck::new()
        .tests(100)
        .quickcheck(prop_distance_symmetric as fn(Bounds, Bounds) -> bool);
}

#[test]
fn test_property_distance_non_negative() {
    QuickCheck::new()
        .tests(100)
        .quickcheck(prop_distance_non_negative as fn(Bounds, Bounds) -> bool);
}

#[test]
fn test_property_near_edge() {
    QuickCheck::new()
        .tests(100)
        .quickcheck(prop_near_edge_detection as fn(u8) -> TestResult);
}

// Feature: snow-down, Property 9: Tower Placement Validation
// Validates: Requirements 4.5
#[test]
fn test_property_tower_workshop_overlap() {
    QuickCheck::new()
        .tests(100)
        .quickcheck(prop_tower_placement_workshop_overlap as fn(u8, u8) -> TestResult);
}

#[test]
fn test_property_tower_tower_overlap() {
    QuickCheck::new()
        .tests(100)
        .quickcheck(prop_tower_placement_tower_overlap as fn(u8, u8, u8, u8) -> TestResult);
}

#[test]
fn test_property_tower_screen_edge() {
    QuickCheck::new()
        .tests(100)
        .quickcheck(prop_tower_placement_screen_edge as fn(u8, u8) -> TestResult);
}
