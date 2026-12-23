module Main where

import Prelude

import Data.Either (either)
import Effect (Effect)
import Effect.Console (log)
import Effect.Exception (message, throw, try)

wide :: Int -> Int -> Int -> Int -> Int -> Int -> Int -> Int -> Int -> Int -> Effect Int
wide a b c d e f g h i j
  | a == 0 = throw ("wide " <> show (b + c + d + e + f + g + h + i + j))
  | otherwise = do
      left <- wide (a - 1) c d e f g h i j b
      right <- wide (a - 1) b d c f e h g j i
      pure (left + right)

narrow :: Int -> Int -> Effect Int
narrow n m
  | n > 100 = do
      x <- narrow (n - 1) m
      narrow (n - 2) x
  | otherwise = wide n m 1 2 3 4 5 6 7 8

caller :: Int -> Effect String
caller n = do
  let label = "label " <> show n
  value <- narrow n n
  other <- narrow (n + 1) value
  log label
  pure (label <> show other)

main :: Effect Unit
main = do
  outcome <- try (caller 2)
  log (either message identity outcome)
  mapped <- try (pure unit >>= \_ -> map caller [ 1, 2 ] # \actions -> case actions of
    [ first, second ] -> append <$> first <*> second
    _ -> pure "")
  log (either message identity mapped)
