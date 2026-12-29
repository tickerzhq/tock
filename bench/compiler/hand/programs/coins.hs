module Prog where

import Data.List (foldl', sortOn)
import qualified Data.Map.Strict as Map
import Data.Ord (Down (..))
import Data.Text (Text)
import qualified Data.Text as T

data In = In { coins :: Map.Map Text Int, pay :: !Int }
data Used = Used { value :: !Int, count :: !Int }
data Best = Best !Int [Used]

solve :: In -> Maybe [Used]
solve (In have total) = case search kinds total 0 [] (Best maxBound []) of
  Best n used | n < maxBound -> Just (reverse used)
  _ -> Nothing
  where
    kinds = sortOn (Down . fst) [(read (T.unpack v), n) | (v, n) <- Map.toList have]

search :: [(Int, Int)] -> Int -> Int -> [Used] -> Best -> Best
search kinds left n used best@(Best least _)
  | n >= least = best
  | left == 0 = Best n used
  | otherwise = case kinds of
      [] -> best
      (v, have) : rest -> foldl' try best [most, most - 1 .. 0]
        where
          most = min have (left `quot` v)
          try b k = search rest (left - k * v) (n + k) (if k > 0 then Used v k : used else used) b
