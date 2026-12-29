import java.util.ArrayList;
import java.util.List;

final class Prog {
  record Event(long at, String what, String car) {}
  record In(long places, List<Event> events) {}
  record Out(long earned, long refused, List<String> inside) {}
  record Parked(String car, long since) {}

  static int find(List<Parked> inside, String car) {
    for (int i = 0; i < inside.size(); i++) if (inside.get(i).car.equals(car)) return i;
    return -1;
  }

  static Out solve(In x) {
    var inside = new ArrayList<Parked>();
    long earned = 0, refused = 0;
    for (var e : x.events) {
      int i = find(inside, e.car);
      if (e.what.equals("in")) {
        if (i >= 0 || inside.size() >= x.places) refused++;
        else inside.add(new Parked(e.car, e.at));
      } else if (i >= 0) {
        long stay = e.at - inside.get(i).since;
        if (stay > 15) earned += Math.min(12, 2 * ((stay + 59) / 60));
        inside.remove(i);
      }
    }
    var cars = new ArrayList<String>(inside.size());
    for (var p : inside) cars.add(p.car);
    return new Out(earned, refused, cars);
  }
}
