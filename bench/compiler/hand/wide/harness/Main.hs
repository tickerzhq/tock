{-# LANGUAGE BangPatterns, OverloadedStrings #-}
-- Main <in.txt> <repeats> <untimed repeats>, writes rows.txt and ns.txt. Making the inputs is not timed.
module Main (main) where

import Control.Exception (evaluate)
import Control.Monad (foldM, replicateM)
import Data.IORef
import qualified Data.Map.Strict as Map
import qualified Data.Text as T
import qualified Data.Text.IO as T
import GHC.Clock (getMonotonicTimeNSec)
import Prog
import System.Environment (getArgs)
import System.Mem (performMinorGC)

type Lines = IORef [T.Text]

getText :: Lines -> IO T.Text
getText r = do
  ls <- readIORef r
  case ls of
    s : rest -> writeIORef r rest >> evaluate (T.copy s)
    [] -> error "the input ends too soon"

getNum :: Lines -> IO Int
getNum r = getText r >>= evaluate . read . T.unpack

list :: (Lines -> IO a) -> Lines -> IO [a]
list one r = getNum r >>= \n -> replicateM n (one r)

dict :: (Lines -> IO a) -> Lines -> IO (Map.Map T.Text a)
dict one r = Map.fromList <$> list (\s -> (,) <$> getText s <*> one s) r

opt :: (Lines -> IO a) -> Lines -> IO (Maybe a)
opt one r = getNum r >>= \n -> if n == 1 then Just <$> one r else pure Nothing

putNum :: Int -> [T.Text]
putNum n = [T.pack (show n)]

putList :: (a -> [T.Text]) -> [a] -> [T.Text]
putList one v = putNum (length v) ++ concatMap one v

putOpt :: (a -> [T.Text]) -> Maybe a -> [T.Text]
putOpt = maybe ["0"] . \one x -> "1" : one x

-- Haskell works a value out only when it is used, so every part of an answer is asked for inside the clock.
allOf :: (a -> ()) -> [a] -> ()
allOf one = foldr (\x r -> one x `seq` r) ()
--GLUE

main :: IO ()
main = do
  [path, a, b] <- getArgs
  whole <- T.lines <$> T.readFile path
  let reps = read a :: Int
      warm = read b
      allInputs = newIORef whole >>= list readIn
  raw <- allInputs
  T.writeFile "rows.txt" (T.unlines (putList putOut (map solve raw)))
  let pass !ns k = do
        xs <- allInputs
        performMinorGC -- what making the inputs left behind is not the program's to clean up
        t <- getMonotonicTimeNSec
        mapM_ (\x -> evaluate (doneOut (solve x))) xs
        end <- getMonotonicTimeNSec
        pure (if k >= warm then ns + end - t else ns)
  ns <- foldM pass 0 [0 .. reps + warm - 1]
  writeFile "ns.txt" (show ns ++ "\n")
