print("hello, rhai!");
let count = 0;
game_loop("WOWOW", || {
  count += 1;
  text(`${count}`, 20.0, 40.0);
});