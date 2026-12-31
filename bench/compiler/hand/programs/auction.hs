module Prog where

import Data.List (foldl')
import qualified Data.Map.Strict as Map
import Data.Text (Text)

data Bid = Bid { who :: !Text, amount :: !Int }
data In = In { reserve :: !Int, bids :: [Bid] }
data Sale = Sale { winner :: !Text, pays :: !Int }
data Best = None | Best !Text !Int !Int

solve :: In -> Maybe Sale
solve (In low offers) = case foldl' step None (zip [0 ..] offers) of
  None -> Nothing
  Best name _ second -> Just (Sale name second)
  where
    final = Map.fromList (zip (map who offers) [0 :: Int ..])
    step best (i, Bid name n)
      | n < low || final Map.! name /= i = best
      | otherwise = case best of
          None -> Best name n low
          Best top most second
            | n > most -> Best name n most
            | otherwise -> Best top most (max second n)
