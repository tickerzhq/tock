module Prog where

import Control.Monad.ST (ST, runST)
import Data.Array.ST (STUArray, newArray, readArray, writeArray)
import Data.Array.Unboxed (UArray, listArray, (!))
import Data.Text (Text)
import qualified Data.Text as T

data Cell = Cell { r :: !Int, c :: !Int } deriving (Eq)
data In = In { rows :: [Text], start :: !Cell, goal :: !Cell }
data Spot = Spot !Int !Int !Int !Bool

solve :: In -> Int
solve (In grid from to)
  | from == to = 0
  | otherwise = runST $ do
      seen <- newArray (0, h * w - 1) False
      writeArray seen (r from * w + c from) True
      search seen [Spot (r from) (c from) 0 False] []
  where
    h = length grid
    w = maximum (map T.length grid)
    cells = listArray (0, h * w - 1) (concatMap T.unpack grid) :: UArray Int Char
    search :: STUArray s Int Bool -> [Spot] -> [Spot] -> ST s Int
    search _ [] [] = pure (-1)
    search seen [] later = search seen (reverse later) []
    search seen (Spot y x moves wait : now) later
      | wait = search seen now (Spot y x (moves + 1) False : later)
      | otherwise = jump jumps later
      where
        jump [] next = search seen now next
        jump ((dy, dx) : js) next
          | b < 0 || b >= h || z < 0 || z >= w = jump js next
          | otherwise = do
              old <- readArray seen i
              case cells ! i of
                cell
                  | old || cell == '#' -> jump js next
                  | b == r to && z == c to -> pure (moves + 1)
                  | otherwise -> writeArray seen i True >> jump js (Spot b z (moves + 1) (cell == '~') : next)
          where
            b = y + dy
            z = x + dx
            i = b * w + z

jumps :: [(Int, Int)]
jumps = [(1, 2), (2, 1), (-1, 2), (-2, 1), (1, -2), (2, -1), (-1, -2), (-2, -1)]
