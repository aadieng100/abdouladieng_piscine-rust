mod areas_volumes;

use areas_volumes::{
    circle_area, cone_volume, cube_volume, parallelepiped_volume, rectangle_area, sphere_volume,
    square_area, triangle_area, triangular_pyramid_volume, GeometricalShapes,
};
// use does_it_fit::*;

pub fn area_fit(
    x: usize,
    y: usize,
    objects: areas_volumes::GeometricalShapes,
    times: usize,
    a: usize,
    b: usize,
) -> bool {
    let rect_area = rectangle_area(x, y);
    match objects {
        GeometricalShapes::Square => (square_area(a) as f64 * times as f64)  <= rect_area as f64,
        GeometricalShapes::Circle => (circle_area(a) * times as f64)  <= rect_area as f64,
        GeometricalShapes::Rectangle => (rectangle_area(a, b) as f64 * times as f64) <= rect_area as f64,
        GeometricalShapes::Triangle => (triangle_area(a, b) * times as f64)  <= rect_area as f64,
    }
}
pub fn volume_fit(
    x: usize,
    y: usize,
    z: usize,
    objects: areas_volumes::GeometricalVolumes,
    times: usize,
    a: usize,
    b: usize,
    c: usize,
) -> bool {
    let box_vol = parallelepiped_volume(x, y, z);
    match objects {
        GeometricalVolumes::Cube => (cube_volume(a) as f64 * times as f64) <= box_vol as f64,
        GeometricalVolumes::Sphere => (sphere_volume(a) * times as f64)  <= box_vol as f64,
        GeometricalVolumes::Cone => (cone_volume(a, b) * times as f64)  <= box_vol as f64,
        GeometricalVolumes::Pyramid => (triangular_pyramid_volume(a, b) * times as f64)  <= box_vol as f64,
        GeometricalVolumes::Parallelepiped => (parallelepiped_volume(a, b, c) as f64 * times as f64 )<= box_vol as f64,
    }
}
