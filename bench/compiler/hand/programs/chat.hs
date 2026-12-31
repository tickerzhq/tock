{-# LANGUAGE OverloadedStrings #-}
module Prog where

import Data.List (foldl')
import Data.Text (Text)
import qualified Data.Text as T

data Message = Message { at :: !Int, sender :: !Text, body :: !Text }
data Block = Block { who :: !Text, first :: !Int, latest :: !Int, text :: !Text, reply :: !(Maybe Text) }

solve :: [Message] -> [Block]
solve = reverse . foldl' add []
  where
    add blocks (Message t name full) = case (split full, blocks) of
      ((Nothing, said), Block w f l old re : rest)
        | w == name && t - l <= 5 -> Block w f t (T.concat [old, " / ", said]) re : rest
      ((re, said), _) -> Block name t t said re : blocks

split :: Text -> (Maybe Text, Text)
split full = case T.stripPrefix "@" full of
  Just rest | (name, said) <- T.break (== ' ') rest, not (T.null name), not (T.null said) -> (Just name, T.drop 1 said)
  _ -> (Nothing, full)
