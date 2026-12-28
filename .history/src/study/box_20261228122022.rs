fn main() {
    let b = Box::new(5);
    // let list = Cons(1, Cons(2, Cons(3, Nil)));
    let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
}
enum List {
    Cons(i32, List),
    Nil,
}
#[derive(Debug)]
struct MyBox<T>(T);
impl<T> Deref for MyBox<T> {
    fn new(x: T) -> MyBox<T> {
        MyBox(x)
    }
}
