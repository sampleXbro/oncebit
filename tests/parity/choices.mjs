/** Repeatable random choices. */
export function random(seed = 1) {
  let state = seed;
  const int = (n) => {
    state = (Math.imul(state, 1103515245) + 12345) & 0x7fffffff;
    return (state >>> 8) % n;
  };
  return { int, pick: (list) => list[int(list.length)] };
}
