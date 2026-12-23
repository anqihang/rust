pub(crate) fn main() {
    let x = String::from("hello");
    let y = "world";
    longest(x.as_str(), y);
    let s: &'static str = "hel"; // 'static 整个程序运行期间有效
}
// 不知道返回x还是y,所有无法判断用谁的生命周期。所有加'a生命周期参数
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}
