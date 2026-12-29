module Prog where

import Data.List (sort)
import Data.Text (Text)
import qualified Data.Text as T

data Guess = Guess { letters :: !Text, black :: !Int, white :: !Int }
data In = In { colors :: !Text, guesses :: [Guess] }
data Out = Out { left :: !Int, first :: !(Maybe Text) }
data Three = Three !Char !Char !Char
data Turn = Turn !Three !Int !Int

solve :: In -> Out
solve (In names gs) = Out (length found) (pack <$> firstOf found)
  where
    abc = sort (T.unpack names)
    turns = [Turn (Three a b c) k w | Guess t k w <- gs, [a, b, c] <- [T.unpack t]]
    found = [s | a <- abc, b <- abc, c <- abc, let s = Three a b c, all (fits abc s) turns]
    pack (Three a b c) = T.pack [a, b, c]
    firstOf xs = case xs of
      x : _ -> Just x
      [] -> Nothing

fits :: [Char] -> Three -> Turn -> Bool
fits abc s@(Three a b c) (Turn g@(Three x y z) k w) = exact == k && shared 0 abc - exact == w
  where
    exact = one a x + one b y + one c z
    shared :: Int -> [Char] -> Int
    shared n [] = n
    shared n (l : ls) = let m = n + min (count l g) (count l s) in m `seq` shared m ls

count :: Char -> Three -> Int
count l (Three a b c) = one a l + one b l + one c l

one :: Char -> Char -> Int
one a b = if a == b then 1 else 0
