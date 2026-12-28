fn main() {
    let b = Box::new(5);
    // let list = Cons(1, Cons(2, Cons(3, Nil)));
    let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
    let x = MyBox::new(5);
    println!("x={}", *(x.deref()));
}
enum List {
    Cons(i32, List),
    Nil,
}
#[derive(Debug)]
struct MyBox<T>(T);
impl<T> Deref for MyBox<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
    fn new(x: T) -> MyBox<T> {
        MyBox(x)
    }
}
