class Cost(val by: String, val amount: Long, val shared: List<String>?)
class In(val people: List<String>, val costs: List<Cost>)
class Payment(val payer: String, val payee: String, val cents: Long)

fun solve(x: In): List<Payment> {
  val balance = HashMap<String, Long>()
  for (name in x.people) balance[name] = 0
  for (cost in x.costs) {
    val shared = cost.shared ?: x.people
    val each = cost.amount / shared.size
    val extra = cost.amount % shared.size
    balance[cost.by] = balance.getValue(cost.by) + cost.amount
    for (i in shared.indices) {
      balance[shared[i]] = balance.getValue(shared[i]) - each - (if (i < extra) 1 else 0)
    }
  }
  val names = x.people.sorted()
  val payments = ArrayList<Payment>()
  while (true) {
    var payer: String? = null
    var payee: String? = null
    var owes = 0L
    var owed = 0L
    for (name in names) {
      val b = balance.getValue(name)
      if (b < owes) {
        payer = name
        owes = b
      }
      if (b > owed) {
        payee = name
        owed = b
      }
    }
    if (payer == null || payee == null) return payments
    val cents = minOf(-owes, owed)
    balance[payer] = owes + cents
    balance[payee] = owed - cents
    payments.add(Payment(payer, payee, cents))
  }
}
