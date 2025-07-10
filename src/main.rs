mod calculation;
mod plot;

fn main() {
    plot::plot_water_level_time_series(&[(-2f64,-1f64),(1f64,1f64)],"1.png").unwrap()
}