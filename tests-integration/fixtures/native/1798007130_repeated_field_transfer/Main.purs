module Main where

import Prelude

import Data.Either (Either(..))
import Effect (Effect)
import Effect.Console (log)
import Effect.Exception (message, try)
import Partial.Unsafe (unsafeCrashWith)

data Box = Box Int
data Row = Row Box Box Int

check :: Int -> Int
check 0 = unsafeCrashWith "zero"
check n = n

repeatFirst :: Row -> Row
repeatFirst row@(Row first _ _) = case row of
  Row again _ n -> Row first again (check n)

total :: Row -> Int
total (Row (Box a) (Box b) n) = a + b + n

main :: Effect Unit
main = do
  log (show (total (repeatFirst (Row (Box 7) (Box 9) 1))))
  let shared = Row (Box 3) (Box 5) 0
  result <- try (pure unit >>= \_ -> pure (repeatFirst shared))
  case result of
    Left error -> log (message error)
    Right row -> log (show (total row))
  log (show (total shared))
