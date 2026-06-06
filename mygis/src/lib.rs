use pgrx::prelude::*;

::pgrx::pg_module_magic!(name, version);
use pgrx::{StringInfo};
use core::ffi::CStr;

#[derive(Copy, Clone, PostgresType)]
// PgVarlenaトレイトのimplを強制する
#[pgvarlena_inoutfuncs]
#[bikeshed_postgres_type_manually_impl_from_into_datum]
pub struct Point2D {
    x: f64,
    y: f64,
}

impl PgVarlenaInOutFuncs for Point2D {
    // parse "POINT(3 4)"
    fn input(input: &CStr) -> PgVarlena<Self> {
        let s: &str =input.to_str().unwrap();
        let upper = s.to_uppercase();
        // let inner = upper.trim_start_matches("POINT(").trim_end_matches(")");
        let inner = upper.strip_prefix("POINT(").and_then(|e| e.strip_suffix(")")).unwrap();
        let x_y = inner.split_once(" ").unwrap();

        let mut result = PgVarlena::<Point2D>::new();
        let x = x_y.0.trim().parse::<f64>().expect("invalid err.");
        let y = x_y.1.trim().parse::<f64>().expect("invalid err.");
        *result = Point2D { x, y };
        result
    }

    fn output(&self, buffer: &mut StringInfo) {
        buffer.push_str(format!("POINT({} {})", self.x, self.y).as_str());
    }
}

#[pg_extern]
fn st_x(point_2d: PgVarlena<Point2D>) -> f64 {
    point_2d.x
}

#[pg_extern]
fn st_y(point_2d: PgVarlena<Point2D>) -> f64 {
    point_2d.y
}

#[pg_extern]
fn st_make_point(x: f64, y: f64) -> PgVarlena<Point2D> {
    let mut result = PgVarlena::<Point2D>::new();
    *result = Point2D {x, y};
    result
}

#[pg_extern]
fn st_distance(a: PgVarlena<Point2D>, b: PgVarlena<Point2D>) -> f64 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt()
}

#[pg_operator]
#[opname(<->)]
fn op_disrance(a: PgVarlena<Point2D>, b: PgVarlena<Point2D>) -> f64 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt()
}

#[pg_operator]
#[opname(<<)]
fn op_left(a: PgVarlena<Point2D>, b: PgVarlena<Point2D>) -> bool {
    if (a.x - b.x) < 0.0 {
        true
    } else {
        false
    }
}

#[pg_operator]
#[opname(<<)]
fn op_right(a: PgVarlena<Point2D>, b: PgVarlena<Point2D>) -> bool {
    if (a.x - b.x) < 0.0 {
        true
    } else {
        false
    }
}
