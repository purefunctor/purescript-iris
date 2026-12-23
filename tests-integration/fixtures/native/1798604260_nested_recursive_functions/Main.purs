module Main where

import Prelude

import Effect (Effect)
import Effect.Console (logShow)

nested :: Int -> Int
nested seed = step13 3
  where
  step0 value = if value <= 0 then seed else if value > 100 then step0 (value - 1) else seed
  step1 value = if value <= 0 then seed else if value > 100 then step1 (value - 1) else seed + step0 (value - 1)
  step2 value = if value <= 0 then seed else if value > 100 then step2 (value - 1) else seed + step1 (value - 1) + step0 (value - 1)
  step3 value = if value <= 0 then seed else if value > 100 then step3 (value - 1) else seed + step2 (value - 1) + step1 (value - 1)
  step4 value = if value <= 0 then seed else if value > 100 then step4 (value - 1) else seed + step3 (value - 1) + step2 (value - 1)
  step5 value = if value <= 0 then seed else if value > 100 then step5 (value - 1) else seed + step4 (value - 1) + step3 (value - 1)
  step6 value = if value <= 0 then seed else if value > 100 then step6 (value - 1) else seed + step5 (value - 1) + step4 (value - 1)
  step7 value = if value <= 0 then seed else if value > 100 then step7 (value - 1) else seed + step6 (value - 1) + step5 (value - 1)
  step8 value = if value <= 0 then seed else if value > 100 then step8 (value - 1) else seed + step7 (value - 1) + step6 (value - 1)
  step9 value = if value <= 0 then seed else if value > 100 then step9 (value - 1) else seed + step8 (value - 1) + step7 (value - 1)
  step10 value = if value <= 0 then seed else if value > 100 then step10 (value - 1) else seed + step9 (value - 1) + step8 (value - 1)
  step11 value = if value <= 0 then seed else if value > 100 then step11 (value - 1) else seed + step10 (value - 1) + step9 (value - 1)
  step12 value = if value <= 0 then seed else if value > 100 then step12 (value - 1) else seed + step11 (value - 1) + step10 (value - 1)
  step13 value = if value <= 0 then seed else if value > 100 then step13 (value - 1) else seed + step12 (value - 1) + step11 (value - 1)

main :: Effect Unit
main = logShow (nested 2)
