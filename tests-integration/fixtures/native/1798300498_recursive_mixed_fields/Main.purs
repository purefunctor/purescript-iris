module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

data Flag = Flag Boolean Char

loop :: Int -> Flag -> Char
loop n flag = case flag of
  Flag true c -> if n == 0 then c else loop (n - 1) (Flag false c)
  Flag false c -> if n == 0 then '!' else loop (n - 1) (Flag true c)

main :: Effect Unit
main = do
  log (show (loop 2 (Flag true 'λ')))
  log (show (loop 3 (Flag true 'λ')))
