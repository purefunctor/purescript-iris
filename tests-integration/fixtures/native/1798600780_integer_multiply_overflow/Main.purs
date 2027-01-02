-- @inline export multiply never
module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

multiply :: Int -> Int -> Int
multiply x y = x * y

main :: Effect Unit
main = do
  log (show (multiply 123456789 987654321))
  log (show (multiply (-2147483648) (-1)))
  log (show (multiply 2147483647 2147483647))
  log (show (multiply 65536 65536))
  log (show (multiply (-7) 6))
  log (show (123456789 * 987654321))
