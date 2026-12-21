module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

data Box = Box (Int -> Int)

apply :: Box -> Int -> Int
apply (Box f) n = f n

big :: (Int -> Int) -> Int -> Int
big step n = step (step n) * 2

step1 :: Int -> Int
step1 n = n + 1

step2 :: Int -> Int
step2 n = n + 2

step3 :: Int -> Int
step3 n = n + 3

step4 :: Int -> Int
step4 n = n + 4

step5 :: Int -> Int
step5 n = n + 5

step6 :: Int -> Int
step6 n = n + 6

step7 :: Int -> Int
step7 n = n + 7

step8 :: Int -> Int
step8 n = n + 8

step9 :: Int -> Int
step9 n = n + 9

step10 :: Int -> Int
step10 n = n + 10

step11 :: Int -> Int
step11 n = n + 11

step12 :: Int -> Int
step12 n = n + 12

step13 :: Int -> Int
step13 n = n + 13

step14 :: Int -> Int
step14 n = n + 14

main :: Effect Unit
main = do
  log (show (apply (Box (big step1)) 1))
  log (show (apply (Box (big step2)) 2))
  log (show (apply (Box (big step3)) 3))
  log (show (apply (Box (big step4)) 4))
  log (show (apply (Box (big step5)) 5))
  log (show (apply (Box (big step6)) 6))
  log (show (apply (Box (big step7)) 7))
  log (show (apply (Box (big step8)) 8))
  log (show (apply (Box (big step9)) 9))
  log (show (apply (Box (big step10)) 10))
  log (show (apply (Box (big step11)) 11))
  log (show (apply (Box (big step12)) 12))
  log (show (apply (Box (big step13)) 13))
  log (show (apply (Box (big step14)) 14))
