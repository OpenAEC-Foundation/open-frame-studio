//! The thresholds of a door as the maker's drawing has them: assemblies of a
//! product and the bottom of the leaf, fixed, taken from the sheets of the
//! drawing (C-324 Holonite, for a door that opens inward; C-336 DTS, for one
//! that opens outward). Local coordinates of a sill: x from the wall side up,
//! y across the depth from the outside face of the frame. The arcs of the
//! drawing are corners.

/// What a piece of an assembly is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Sill,
    Leaf,
    /// The weather bar at the foot of the leaf.
    WeatherBar,
    /// The draught strip between the leaf and the threshold.
    Gasket,
}

/// A piece of an assembly: a filled outline, and what it is.
pub struct Piece {
    pub part: Part,
    pub points: &'static [[f64; 2]],
}

/// A threshold with the bottom of the leaf standing on it.
pub struct Assembly {
    pub name: &'static str,
    pub pieces: &'static [Piece],
    /// The lines of the drawing: outlines, walls of chambers, the hardware.
    pub lines: &'static [[[f64; 2]; 2]],
    /// How deep the product goes across the frame, and how high it stands.
    pub depth: f64,
    pub height: f64,
    /// How high the product itself comes: what one steps over.
    pub step: f64,
}

// Holonite, C-324 (Binnendr-deur): the blue pieces and the lines of the sheet.
const HOLONITE_PIECE_0: &[[f64; 2]] = &[[38.1, 61.5], [49.0, 61.5], [52.0, 58.5], [52.0, 51.1], [51.8, 50.0], [37.2, 14.1], [37.0, 13.0], [37.0, 0.4], [34.1, -2.6], [20.1, -3.0], [38.1, 61.5]];
const HOLONITE_PIECE_1: &[[f64; 2]] = &[[38.1, 61.5], [20.1, -3.0], [13.8, -3.1], [32.1, 62.2], [33.0, 61.5], [38.1, 61.5]];
const HOLONITE_PIECE_2: &[[f64; 2]] = &[[32.0, 70.4], [32.0, 62.5], [32.1, 62.2], [13.8, -3.1], [0.0, -3.5], [0.0, 70.4], [32.0, 70.4]];
const HOLONITE_PIECE_3: &[[f64; 2]] = &[[32.0, 76.4], [32.0, 70.4], [0.0, 70.4], [0.0, 76.4], [32.0, 76.4]];
const HOLONITE_PIECE_4: &[[f64; 2]] = &[[37.0, 112.5], [37.0, 91.8], [36.1, 89.7], [32.9, 86.4], [32.0, 84.3], [32.0, 76.4], [0.0, 76.4], [0.0, 112.5], [37.0, 112.5]];
// the leaf, its weather bar and its draught strip, closed along the lines of the sheet
const HOLONITE_LEAF: &[[f64; 2]] = &[[57.1, 62.5], [57.1, 55.5], [60.1, 52.5], [167.7, 52.5], [167.7, 107.5], [44.1, 107.5], [42.1, 105.5], [42.1, 69.5], [44.1, 67.5], [65.1, 67.5], [65.1, 62.5]];
const HOLONITE_BAR: &[[f64; 2]] = &[[60.1, 52.5], [60.1, 39.5], [68.1, 39.5], [68.1, 29.5], [60.1, 25.5], [60.1, 17.5], [76.2, 17.5], [117.7, 35.0], [122.8, 52.5]];
const HOLONITE_GASKET: &[[f64; 2]] = &[[49.0, 61.5], [57.1, 62.5], [65.1, 62.5], [65.1, 67.5], [44.1, 67.5], [44.1, 61.5]];
const HOLONITE_LINES: &[[[f64; 2]; 2]] = &[[[37.0,91.8], [37.0,112.5]], [[42.1,105.5], [42.1,69.5]], [[0.0,-3.5], [0.0,112.5]], [[32.0,76.4], [0.0,76.4]], [[32.0,70.4], [0.0,70.4]], [[13.8,-3.1], [32.1,62.3]], [[0.0,-3.5], [79.1,-1.5]], [[122.8,57.5], [102.8,57.5]], [[167.7,-1.5], [84.0,-1.5]], [[76.2,17.5], [117.7,35.0]], [[37.2,14.1], [51.8,50.0]], [[20.1,-3.0], [38.1,61.5]], [[60.1,52.5], [60.1,39.5]], [[60.1,17.5], [76.2,17.5]], [[60.1,25.5], [68.1,29.5]], [[68.1,39.5], [60.1,39.5]], [[37.0,0.4], [37.0,13.0]], [[37.0,0.4], [34.1,-2.6]], [[37.0,13.0], [37.2,14.1]], [[60.1,17.5], [60.1,25.5]], [[60.1,25.5], [60.1,17.5]], [[84.0,-1.5], [84.0,20.8]], [[82.0,1.5], [82.0,20.0]], [[82.0,1.5], [79.1,-1.5]], [[82.0,1.5], [84.0,1.5]], [[68.1,29.5], [68.1,39.5]], [[57.1,62.5], [65.1,62.5]], [[65.1,67.5], [44.1,67.5]], [[44.1,61.5], [65.1,67.5]], [[65.1,62.5], [44.1,67.5]], [[60.1,52.5], [102.8,52.5]], [[32.0,62.5], [32.0,84.3]], [[33.0,61.5], [49.0,61.5]], [[33.0,61.5], [32.0,62.5]], [[52.0,58.5], [52.0,51.1]], [[57.1,55.5], [57.1,62.5]], [[52.0,51.1], [51.8,50.0]], [[60.1,52.5], [57.1,55.5]], [[42.1,69.5], [44.1,67.5]], [[44.1,67.5], [44.1,61.5]], [[49.0,61.5], [52.0,58.5]], [[49.0,61.5], [57.1,62.5]], [[36.1,89.7], [32.9,86.4]], [[32.0,84.3], [32.9,86.4]], [[37.0,91.8], [36.1,89.7]], [[65.1,62.5], [65.1,67.5]], [[102.8,57.5], [102.8,52.5]], [[117.7,35.0], [122.8,52.5]], [[122.8,52.5], [167.7,52.5]], [[122.8,52.5], [122.8,57.5]], [[49.0,112.5], [0.0,112.5]], [[84.0,112.5], [167.7,112.5]], [[44.1,107.5], [167.7,107.5]], [[49.0,112.5], [79.0,112.5]], [[42.1,105.5], [44.1,107.5]], [[79.0,112.5], [82.0,109.5]], [[82.0,109.5], [84.0,109.5]], [[82.0,107.5], [82.0,109.5]], [[84.0,107.5], [84.0,112.5]]];
pub const HOLONITE: Assembly = Assembly {
    name: "Holonite",
    pieces: &[Piece { part: Part::Sill, points: HOLONITE_PIECE_0 }, Piece { part: Part::Sill, points: HOLONITE_PIECE_1 }, Piece { part: Part::Sill, points: HOLONITE_PIECE_2 }, Piece { part: Part::Sill, points: HOLONITE_PIECE_3 }, Piece { part: Part::Sill, points: HOLONITE_PIECE_4 }, Piece { part: Part::Leaf, points: HOLONITE_LEAF }, Piece { part: Part::WeatherBar, points: HOLONITE_BAR }, Piece { part: Part::Gasket, points: HOLONITE_GASKET }],
    lines: HOLONITE_LINES,
    depth: 116.0,
    height: 52.0,
    step: 52.0,
};

// DTS, C-336 (Bu-dr. deuren): the green lines of the product and the yellow bottom of the leaf.
const DTS_LEAF_0: &[[f64; 2]] = &[[59.3, 24.0], [57.3, 26.1], [59.2, 60.1], [61.2, 62.0], [80.3, 62.0], [80.3, 67.0], [137.9, 67.0], [137.9, 24.0], [59.3, 24.0]];
const DTS_LEAF_1: &[[f64; 2]] = &[[74.3, 67.0], [74.3, 76.0], [76.3, 78.0], [137.9, 78.0], [137.9, 67.0], [74.3, 67.0]];
const DTS_SILL: &[[f64; 2]] = &[[0.0, 0.0], [44.2, 0.0], [47.2, 2.7], [51.3, 59.0], [44.0, 59.0], [44.0, 67.0], [60.0, 67.0], [60.0, 74.0], [65.0, 74.0], [65.0, 80.0], [60.0, 80.0], [60.0, 96.0], [67.0, 96.0], [67.0, 111.0], [64.0, 114.0], [0.0, 114.0]];
const DTS_LINES: &[[[f64; 2]; 2]] = &[[[51.3,59.0], [44.0,59.0]], [[60.0,67.0], [44.0,67.0]], [[27.7,0.0], [18.3,3.4]], [[27.7,0.0], [49.3,59.0]], [[17.1,0.0], [42.3,67.0]], [[0.0,0.0], [0.0,114.0]], [[47.2,2.7], [44.2,0.0]], [[44.2,0.0], [27.7,0.0]], [[17.1,0.0], [0.0,0.0]], [[64.0,114.0], [0.0,114.0]], [[60.0,80.0], [60.0,96.0]], [[51.3,59.0], [47.2,2.7]], [[65.0,80.0], [60.0,80.0]], [[65.0,74.0], [60.0,74.0]], [[60.0,67.0], [60.0,74.0]], [[65.0,74.0], [65.0,80.0]], [[44.0,59.0], [44.0,67.0]], [[67.0,96.0], [60.0,96.0]], [[64.0,114.0], [67.0,111.0]], [[67.0,96.0], [67.0,111.0]], [[97.0,0.0], [97.0,24.0]], [[97.0,78.0], [97.0,114.0]], [[50.2,0.0], [47.2,3.2]], [[96.0,0.0], [96.0,24.0]], [[96.0,78.0], [96.0,114.0]], [[97.0,0.0], [96.0,0.0]], [[50.2,0.0], [96.0,0.0]], [[51.3,59.0], [47.2,3.2]], [[97.0,114.0], [96.0,114.0]], [[67.0,111.0], [70.0,114.0]], [[70.0,114.0], [96.0,114.0]], [[48.4,19.0], [96.0,19.0]]];
pub const DTS: Assembly = Assembly {
    name: "DTS",
    pieces: &[Piece { part: Part::Sill, points: DTS_SILL }, Piece { part: Part::Leaf, points: DTS_LEAF_0 }, Piece { part: Part::Leaf, points: DTS_LEAF_1 }],
    lines: DTS_LINES,
    depth: 114.0,
    height: 97.0,
    step: 67.0,
};
