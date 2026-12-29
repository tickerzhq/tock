def fits(letters, secret, guess, black, white)
  exact = 0
  exact += 1 if guess[0] == secret[0]
  exact += 1 if guess[1] == secret[1]
  exact += 1 if guess[2] == secret[2]
  return false if exact != black
  shared = 0
  letters.each { |c| shared += [guess.count(c), secret.count(c)].min }
  shared - exact == white
end

def solve(x)
  letters = x["colors"].chars.sort
  guesses = x["guesses"].map { |guess, black, white| [guess.chars, black, white] }
  left = 0
  first = nil
  letters.each do |a|
    letters.each do |b|
      letters.each do |c|
        secret = [a, b, c]
        next unless guesses.all? { |guess, black, white| fits(letters, secret, guess, black, white) }
        left += 1
        first ||= secret.join
      end
    end
  end
  { "left" => left, "first" => first }
end
