module Prog where

import Data.List (foldl', nub, sort, sortOn)
import qualified Data.Map.Strict as Map
import Data.Text (Text)

data Link = Link { a :: !Text, b :: !Text, minutes :: !Int }
data In = In { links :: [Link], start :: !Text, off :: [Text] }
data Reached = Reached { name :: !Text, at :: !Int }
data Out = Out { times :: [Reached], missed :: [Text] }
data Times = Times !Bool !(Map.Map Text Int)

solve :: In -> Out
solve (In ls from dead) = Out reached gone
  where
    known = spread (Map.singleton from 0)
    reached = [Reached n t | (n, t) <- sortOn (\(n, t) -> (t, n)) (Map.toList known)]
    gone = sort (nub [n | Link x y _ <- ls, n <- [x, y], Map.notMember n known])
    spread ts = case foldl' both (Times False ts) ls of
      Times True next -> spread next
      Times False next -> next
    both ts (Link x y m) = pass y x m (pass x y m ts)
    pass x y m old@(Times _ ts) = case Map.lookup x ts of
      Just t | x == from || x `notElem` dead, maybe True (> t + m) (Map.lookup y ts) -> Times True (Map.insert y (t + m) ts)
      _ -> old
