use screen_model::writes;

fn main() {
    for batch in [32, 8] {
        let count = writes(64, 8, batch).expect("valid display geometry");
        println!("{batch} pixels, {} bytes, {count} writes", batch * 2);
    }
}
