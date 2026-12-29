import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;

final class Prog {
  record Cost(String by, long amount, List<String> shared) {}
  record In(List<String> people, List<Cost> costs) {}
  record Payment(String payer, String payee, long cents) {}

  static List<Payment> solve(In x) {
    var balance = new HashMap<String, Long>();
    for (var name : x.people) balance.put(name, 0L);
    for (var cost : x.costs) {
      var shared = cost.shared == null ? x.people : cost.shared;
      long each = cost.amount / shared.size(), extra = cost.amount % shared.size();
      balance.put(cost.by, balance.get(cost.by) + cost.amount);
      for (int i = 0; i < shared.size(); i++) {
        balance.put(shared.get(i), balance.get(shared.get(i)) - each - (i < extra ? 1 : 0));
      }
    }
    var names = new ArrayList<>(x.people);
    names.sort(null);
    var payments = new ArrayList<Payment>();
    while (true) {
      String payer = null, payee = null;
      long owes = 0, owed = 0;
      for (var name : names) {
        long b = balance.get(name);
        if (b < owes) {
          payer = name;
          owes = b;
        }
        if (b > owed) {
          payee = name;
          owed = b;
        }
      }
      if (payer == null || payee == null) return payments;
      long cents = Math.min(-owes, owed);
      balance.put(payer, owes + cents);
      balance.put(payee, owed - cents);
      payments.add(new Payment(payer, payee, cents));
    }
  }
}
