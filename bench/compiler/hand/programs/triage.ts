type Patient = [string, number, number, number];

export function solve(patients: Patient[]) {
  const seen = patients.map(() => false);
  const visits: [string, number][] = [];
  let now = 0;
  while (visits.length < patients.length) {
    let pick = -1;
    let top = 0;
    let next = -1;
    for (let i = 0; i < patients.length; i++) {
      if (seen[i]) continue;
      const [, arrives, urgency] = patients[i];
      if (arrives > now) {
        if (next < 0 || arrives < next) next = arrives;
        continue;
      }
      const level = urgency + Math.floor((now - arrives) / 10);
      if (pick < 0 || level > top || (level === top && arrives < patients[pick][1])) {
        pick = i;
        top = level;
      }
    }
    if (pick < 0) {
      now = next;
      continue;
    }
    seen[pick] = true;
    visits.push([patients[pick][0], now]);
    now += patients[pick][3];
  }
  return visits;
}
