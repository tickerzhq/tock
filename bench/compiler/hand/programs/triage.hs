module Prog where

import Data.List (foldl')
import Data.Text (Text)

data Patient = Patient { patient :: !Text, arrives :: !Int, urgency :: !Int, needs :: !Int }
data Visit = Visit { name :: !Text, at :: !Int }
data Pick = None | Pick !Int !Int !Patient

solve :: [Patient] -> [Visit]
solve patients = go 0 (zip [0 ..] patients)
  where
    go _ [] = []
    go now waiting = case foldl' (best now) None waiting of
      None -> go (minimum (map (arrives . snd) waiting)) waiting
      Pick i _ p -> Visit (patient p) now : go (now + needs p) (remove i waiting)

best :: Int -> Pick -> (Int, Patient) -> Pick
best now pick (i, p)
  | arrives p > now = pick
  | otherwise = case pick of
      Pick _ top q | level < top || (level == top && arrives p >= arrives q) -> pick
      _ -> Pick i level p
  where
    level = urgency p + (now - arrives p) `quot` 10

remove :: Int -> [(Int, Patient)] -> [(Int, Patient)]
remove i (x : xs)
  | fst x == i = xs
  | otherwise = x : remove i xs
remove _ [] = []
