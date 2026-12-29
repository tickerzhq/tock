static class Prog {
  public record Cost(string By, long Amount, List<string>? Shared);
  public record In(List<string> People, List<Cost> Costs);
  public record Payment(string Payer, string Payee, long Cents);

  public static List<Payment> Solve(In x) {
    var balance = new Dictionary<string, long>();
    foreach (string name in x.People) balance[name] = 0;
    foreach (var cost in x.Costs) {
      var shared = cost.Shared ?? x.People;
      var (each, extra) = Math.DivRem(cost.Amount, shared.Count);
      balance[cost.By] += cost.Amount;
      for (int i = 0; i < shared.Count; i++) balance[shared[i]] -= each + (i < extra ? 1 : 0);
    }
    var names = new List<string>(x.People);
    names.Sort(string.CompareOrdinal);
    var payments = new List<Payment>();
    while (true) {
      string? payer = null, payee = null;
      long owes = 0, owed = 0;
      foreach (string name in names) {
        long b = balance[name];
        if (b < owes) {
          payer = name;
          owes = b;
        }
        if (b > owed) {
          payee = name;
          owed = b;
        }
      }
      if (payer is null || payee is null) return payments;
      long cents = Math.Min(-owes, owed);
      balance[payer] = owes + cents;
      balance[payee] = owed - cents;
      payments.Add(new(payer, payee, cents));
    }
  }
}
