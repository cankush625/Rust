use std::cell::Cell;

struct Guard<'a> {
    count: &'a Cell<i32>,
}

impl Drop for Guard<'_> {
    fn drop(&mut self) {
        self.count.set(self.count.get() - 1);
        println!("dropped, count = {}", self.count.get());
    }
}

fn start(count: &Cell<i32>) -> Guard<'_> {
    count.set(count.get() + 1);
    println!("started, count = {}", count.get());
    Guard { count }
}

pub fn main() {
    let count = Cell::new(0);

    {
        let _g = start(&count);   // count = 1
        println!("working...");
    }                             // _g dropped here → count = 0

    let _ = start(&count);        // dropped immediately → count = 0
    println!("after `let _`");
}

// Output:
// started, count = 1
// working...
// dropped, count = 0
// started, count = 1
// dropped, count = 0
// after `let _`
