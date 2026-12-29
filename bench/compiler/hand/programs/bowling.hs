module Prog where

type In = [Int]

solve :: In -> [Int]
solve = go (10 :: Int) 0
  where
    go 0 _ _ = []
    go left total balls = case balls of
      10 : rest@(b : c : _) -> add (10 + b + c) rest
      10 : _ -> []
      a : b : rest
        | a + b /= 10 -> add (a + b) rest
        | c : _ <- rest -> add (10 + c) rest
      _ -> []
      where
        add n rest = let now = total + n in now `seq` now : go (left - 1) now rest
