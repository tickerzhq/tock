type Input = { places: number; events: [number, string, string][] };

export function solve({ places, events }: Input) {
  const inside: { car: string; since: number }[] = [];
  let earned = 0;
  let refused = 0;
  for (const [at, what, car] of events) {
    const i = inside.findIndex((x) => x.car === car);
    if (what === "in") {
      if (i >= 0 || inside.length >= places) refused++;
      else inside.push({ car, since: at });
    } else if (i >= 0) {
      const stay = at - inside[i].since;
      if (stay > 15) earned += Math.min(12, 2 * Math.floor((stay + 59) / 60));
      inside.splice(i, 1);
    }
  }
  return { earned, refused, inside: inside.map((x) => x.car) };
}
