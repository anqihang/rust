fn main() {
    let b = Box::new(5);
    // let list = Cons(1, Cons(2, Cons(3, Nil)));
    let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
    let x = MyBox::new(5);
    println!("x={}", *(x.deref()));
    let listRc = Rc::new(Cons(1, Rc::new(Cons(2, Rc::new(Cons(3, Rc::new(Nil)))))));
    let a = Rc::clone(&listRc); // clone只增加计数
    let b = Rc::clone(&listRc);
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
// Rc<T> 引用记数,只能用于单线程
enum ListRc {
    Cons(i32, Rc<ListRc>),
    Nil,
}
// RefCell<T> 运行时错误
