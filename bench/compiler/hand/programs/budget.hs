module Prog where

import Data.List (foldl')
import qualified Data.Map.Strict as Map
import Data.Maybe (fromMaybe)
import Data.Text (Text)

data Cost = Cost { by :: !Text, amount :: !Int, shared :: Maybe [Text] }
data In = In { people :: [Text], costs :: [Cost] }
data Payment = Payment { payer :: !Text, payee :: !Text, cents :: !Int }
data Ends = Ends !Text !Int !Text !Int

solve :: In -> [Payment]
solve (In names spent) = settle (foldl' pay (Map.fromList [(n, 0) | n <- names]) spent)
  where
    pay balance (Cost who n for) = foldl' owe (Map.adjust (+ n) who balance) (zip [0 ..] group)
      where
        group = fromMaybe names for
        (each, extra) = n `quotRem` length group
        owe m (i, name) = Map.adjust (subtract (if i < extra then each + 1 else each)) name m

settle :: Map.Map Text Int -> [Payment]
settle balance
  | owes == 0 || owed == 0 = []
  | otherwise = Payment low high n : settle (Map.insert low (owes + n) (Map.insert high (owed - n) balance))
  where
    Ends low owes high owed = Map.foldlWithKey' ends (Ends mempty 0 mempty 0) balance
    n = min (negate owes) owed
    ends e@(Ends l o h w) name have
      | have < o = Ends name have h w
      | have > w = Ends l o name have
      | otherwise = e
