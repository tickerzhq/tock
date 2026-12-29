{-# LANGUAGE OverloadedStrings #-}
module Prog where

import Data.List (foldl', transpose, unfoldr)
import Data.Text (Text)
import qualified Data.Text as T

data In = In { cards :: [Int], steps :: [Text] }

solve :: In -> [Int]
solve (In deck todo) = foldl' step deck todo

step :: [Int] -> Text -> [Int]
step deck text = case T.words text of
  ["cut", n] -> let (top, rest) = splitAt (place (number n)) deck in rest ++ top
  ["deal", n] -> concatMap reverse (transpose (chunks (number n) deck))
  ["flip"] -> reverse deck
  ["burn"] -> drop 1 deck
  _ -> let (top, rest) = splitAt ((length deck + 1) `quot` 2) deck in weave top rest
  where
    place n = if n < 0 then length deck + n else n

number :: Text -> Int
number = read . T.unpack

chunks :: Int -> [Int] -> [[Int]]
chunks n = unfoldr (\xs -> if null xs then Nothing else Just (splitAt n xs))

weave :: [Int] -> [Int] -> [Int]
weave (a : as) bs = a : weave bs as
weave [] bs = bs
