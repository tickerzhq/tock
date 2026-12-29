module Prog where

import qualified Data.IntMap.Strict as IntMap
import qualified Data.Map.Strict as Map
import Data.Text (Text)
import qualified Data.Text as T

data In = In { debt :: !Int, percent :: !Int, pay :: !Int, extra :: Map.Map Text Int }
data Plan = Plan { years :: !Int, interest :: !Int, final :: !Int }

solve :: In -> Maybe Plan
solve (In owed rate yearly more) = go owed (Plan 0 0 0)
  where
    extras = IntMap.fromList [(read (T.unpack y), n) | (y, n) <- Map.toList more]
    lastExtra = maybe 0 fst (IntMap.lookupMax extras)
    go left (Plan y i f)
      | left <= 0 = Just (Plan y i f)
      | after >= left && lastExtra <= year = Nothing
      | otherwise = go after (Plan year (i + added) paid)
      where
        year = y + 1
        added = (left * rate * 2 + 100) `quot` 200
        paid = min (left + added) (yearly + IntMap.findWithDefault 0 year extras)
        after = left + added - paid
