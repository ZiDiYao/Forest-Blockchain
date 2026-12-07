fn main() {
    #[cfg(feature = "native")]
    forest_render::run();

    #[cfg(not(feature = "native"))]
    println!(
        "Forest desktop foundation. Launch the graphics shell with: \
         cargo run -p forest-desktop --features native"
    );
}
