Party = Struct.new(:name, :votes, :seats)

def solve(x)
  votes = x["votes"]
  bar = x["bar"] * votes.values.sum
  parties = []
  votes.each { |name, n| parties << Party.new(name, n, 0) if n * 100 >= bar }
  return [] if parties.empty?
  parties.sort_by!(&:name)
  x["seats"].times do
    best = parties[0]
    parties.each do |party|
      a = party.votes * (best.seats + 1)
      b = best.votes * (party.seats + 1)
      best = party if a > b || (a == b && party.votes > best.votes)
    end
    best.seats += 1
  end
  won = []
  parties.each { |party| won << [party.name, party.seats] if party.seats > 0 }
  won.sort_by { |name, seats| [-seats, name] }
end
