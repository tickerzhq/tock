{-# LANGUAGE OverloadedStrings #-}
module Prog where

import Data.List (foldl')
import Data.Text (Text)

data Event = Event { at :: !Int, what :: !Text, car :: !Text }
data In = In { places :: !Int, events :: [Event] }
data Out = Out { earned :: !Int, refused :: !Int, inside :: [Text] }
data Lot = Lot !Int !Int [(Text, Int)]

solve :: In -> Out
solve x = Out money no (reverse (map fst cars))
  where
    Lot money no cars = foldl' step (Lot 0 0 []) (events x)
    step (Lot e r ps) (Event t w c) = case lookup c ps of
      Nothing | w /= "in" -> Lot e r ps
              | length ps < places x -> Lot e r ((c, t) : ps)
      Just since | w /= "in" -> Lot (e + fee (t - since)) r (filter ((/= c) . fst) ps)
      _ -> Lot e (r + 1) ps

fee :: Int -> Int
fee stay
  | stay > 15 = min 12 (2 * ((stay + 59) `quot` 60))
  | otherwise = 0
