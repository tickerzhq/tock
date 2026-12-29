module Prog where

import Data.List (foldl', sortBy, sortOn)
import qualified Data.Map.Strict as Map
import Data.Ord (Down (..), comparing)
import Data.Text (Text)

data In = In { places :: !Int, votes :: Map.Map Text Int, bar :: !Int }
data Party = Party !Text !Int !Int
data Won = Won { name :: !Text, seats :: !Int }

solve :: In -> [Won]
solve (In total ballots low) = sortBy (comparing (Down . seats) <> comparing name) won
  where
    allVotes = sum ballots
    parties = [Party p n 0 | (p, n) <- Map.toAscList ballots, n * 100 >= low * allVotes]
    won = [Won p s | Party p _ s <- share total parties, s > 0]

share :: Int -> [Party] -> [Party]
share 0 parties = parties
share _ [] = []
share left parties@(first : rest) = share (left - 1) (map give parties)
  where
    Party best _ _ = foldl' better first rest
    give (Party p n s) | p == best = Party p n (s + 1)
    give party = party

better :: Party -> Party -> Party
better a@(Party _ n s) b@(Party _ m t)
  | l > r || (l == r && m > n) = b
  | otherwise = a
  where
    l = m * (s + 1)
    r = n * (t + 1)
