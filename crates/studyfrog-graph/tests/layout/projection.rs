//! Projection of the layout into the view, and picking the node nearest a point.

use studyfrog_graph::params::params_default;
use studyfrog_graph::view::{View, nearest, project, view_fit};

use super::run;

#[test]
fn projection_and_picking() {
    let p = params_default();
    let l = run(3, &[(0, 1)], 20, 1, &p);
    let v = View {
        zoom: 2.0,
        center_x: l.x[0],
        center_y: l.y[0],
    };
    let (mut sx, mut sy) = (vec![0.0; 3], vec![0.0; 3]);
    project(&l, &v, 100.0, 50.0, &mut sx, &mut sy);
    assert_eq!(
        (sx[0], sy[0]),
        (100.0, 50.0),
        "the centred node lands on the origin"
    );
    assert_eq!(nearest(&sx, &sy, 101.0, 51.0, 5.0), Some(0));
    assert_eq!(nearest(&sx, &sy, -9999.0, 0.0, 5.0), None);
    assert!(view_fit(&l, 800.0, 600.0).zoom > 0.0);
}
