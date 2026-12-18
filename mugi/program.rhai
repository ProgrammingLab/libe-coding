print("hello, rhai!");
let count = 0;
quad("WOWOW", || {
  count += 1;
  text(`${count}`, 20.0, 40.0);
});