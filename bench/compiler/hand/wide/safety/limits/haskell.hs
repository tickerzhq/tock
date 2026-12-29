import System.Environment (getArgs)

count :: Int -> Int -> Int
count n i = if n == 0 then count n (i + 1) else i

main :: IO ()
main = do
  [text] <- getArgs
  let n = read text :: Int
  print (n + 1 + count n 0)
