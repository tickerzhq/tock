{-# LANGUAGE OverloadedStrings #-}
module Prog where

import Data.Foldable (toList)
import Data.List (foldl')
import Data.Sequence (Seq (..))
import qualified Data.Sequence as Seq
import Data.Text (Text)

data Move = Move { what :: !Text, count :: !Int, cost :: !Int }
data Lot = Lot { n :: !Int, price :: !Int }
data Out = Out { profit :: !Int, missed :: !Int, left :: [Lot] }
data Shop = Shop !Int !Int !Int !(Seq Lot)

solve :: [Move] -> Out
solve moves = Out gain miss (toList lots)
  where
    Shop gain miss _ lots = foldl' step (Shop 0 0 0 Seq.empty) moves
    step (Shop g m held stock) (Move w k p) = case w of
      "buy" -> Shop g m (held + k) (stock :|> Lot k p)
      "sell"
        | held < k -> Shop g (m + 1) held stock
        | otherwise -> sell k p g m (held - k) stock
      _ -> spoil k g m held stock

sell :: Int -> Int -> Int -> Int -> Int -> Seq Lot -> Shop
sell k p g m held stock = case stock of
  Lot have paid :<| rest | k > 0 ->
    let gain = g + min k have * (p - paid)
     in if k < have
          then Shop gain m held (Lot (have - k) paid :<| rest)
          else sell (k - have) p gain m held rest
  _ -> Shop g m held stock

spoil :: Int -> Int -> Int -> Int -> Seq Lot -> Shop
spoil k g m held stock = case stock of
  rest :|> Lot have paid | k > 0 ->
    let gain = g - min k have * paid
     in if k < have
          then Shop gain m (held - k) (rest :|> Lot (have - k) paid)
          else spoil (k - have) gain m (held - have) rest
  _ -> Shop g m held stock
