// Each role needs several two-observation identity proofs, not just signal grace.
// Allow 20 s for those proofs and a fresh retry together; process_snapshot caps each ps child at 2 s,
// and retrying or switching roles never resets this overall allowance.
export function stop_budget(milliseconds = 20000) {
  const deadline = performance.now() + milliseconds;
  return (cap = Infinity) => {
    const remaining = Math.floor(deadline - performance.now());
    if (remaining < 1) throw new Error('stop deadline exhausted');
    return Math.min(cap, remaining);
  };
}
