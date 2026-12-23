module Main where

import Prelude

import Effect (Effect)
import Effect.Console (logShow)
import Effect.Ref as Ref

nested :: Int -> { run :: Int -> Int, other :: Int -> Int }
nested _ = { run: step31, other: step30 }
  where
  step0 value = if value <= 0 then 1 else if value > 100 then step0 (value - 1) else 1
  step1 value = if value <= 0 then 1 else if value > 100 then step1 (value - 1) else 1 + step0 (value - 1)
  step2 value = if value <= 0 then 1 else if value > 100 then step2 (value - 1) else 1 + step0 (value - 1) + step1 (value - 1)
  step3 value = if value <= 0 then 1 else if value > 100 then step3 (value - 1) else 1 + step0 (value - 1) + step1 (value - 1) + step2 (value - 1)
  step4 value = if value <= 0 then 1 else if value > 100 then step4 (value - 1) else 1 + step1 (value - 1) + step2 (value - 1) + step3 (value - 1)
  step5 value = if value <= 0 then 1 else if value > 100 then step5 (value - 1) else 1 + step2 (value - 1) + step3 (value - 1) + step4 (value - 1)
  step6 value = if value <= 0 then 1 else if value > 100 then step6 (value - 1) else 1 + step3 (value - 1) + step4 (value - 1) + step5 (value - 1)
  step7 value = if value <= 0 then 1 else if value > 100 then step7 (value - 1) else 1 + step4 (value - 1) + step5 (value - 1) + step6 (value - 1)
  step8 value = if value <= 0 then 1 else if value > 100 then step8 (value - 1) else 1 + step5 (value - 1) + step6 (value - 1) + step7 (value - 1)
  step9 value = if value <= 0 then 1 else if value > 100 then step9 (value - 1) else 1 + step6 (value - 1) + step7 (value - 1) + step8 (value - 1)
  step10 value = if value <= 0 then 1 else if value > 100 then step10 (value - 1) else 1 + step7 (value - 1) + step8 (value - 1) + step9 (value - 1)
  step11 value = if value <= 0 then 1 else if value > 100 then step11 (value - 1) else 1 + step8 (value - 1) + step9 (value - 1) + step10 (value - 1)
  step12 value = if value <= 0 then 1 else if value > 100 then step12 (value - 1) else 1 + step9 (value - 1) + step10 (value - 1) + step11 (value - 1)
  step13 value = if value <= 0 then 1 else if value > 100 then step13 (value - 1) else 1 + step10 (value - 1) + step11 (value - 1) + step12 (value - 1)
  step14 value = if value <= 0 then 1 else if value > 100 then step14 (value - 1) else 1 + step11 (value - 1) + step12 (value - 1) + step13 (value - 1)
  step15 value = if value <= 0 then 1 else if value > 100 then step15 (value - 1) else 1 + step12 (value - 1) + step13 (value - 1) + step14 (value - 1)
  step16 value = if value <= 0 then 1 else if value > 100 then step16 (value - 1) else 1 + step13 (value - 1) + step14 (value - 1) + step15 (value - 1)
  step17 value = if value <= 0 then 1 else if value > 100 then step17 (value - 1) else 1 + step14 (value - 1) + step15 (value - 1) + step16 (value - 1)
  step18 value = if value <= 0 then 1 else if value > 100 then step18 (value - 1) else 1 + step15 (value - 1) + step16 (value - 1) + step17 (value - 1)
  step19 value = if value <= 0 then 1 else if value > 100 then step19 (value - 1) else 1 + step16 (value - 1) + step17 (value - 1) + step18 (value - 1)
  step20 value = if value <= 0 then 1 else if value > 100 then step20 (value - 1) else 1 + step17 (value - 1) + step18 (value - 1) + step19 (value - 1)
  step21 value = if value <= 0 then 1 else if value > 100 then step21 (value - 1) else 1 + step18 (value - 1) + step19 (value - 1) + step20 (value - 1)
  step22 value = if value <= 0 then 1 else if value > 100 then step22 (value - 1) else 1 + step19 (value - 1) + step20 (value - 1) + step21 (value - 1)
  step23 value = if value <= 0 then 1 else if value > 100 then step23 (value - 1) else 1 + step20 (value - 1) + step21 (value - 1) + step22 (value - 1)
  step24 value = if value <= 0 then 1 else if value > 100 then step24 (value - 1) else 1 + step21 (value - 1) + step22 (value - 1) + step23 (value - 1)
  step25 value = if value <= 0 then 1 else if value > 100 then step25 (value - 1) else 1 + step22 (value - 1) + step23 (value - 1) + step24 (value - 1)
  step26 value = if value <= 0 then 1 else if value > 100 then step26 (value - 1) else 1 + step23 (value - 1) + step24 (value - 1) + step25 (value - 1)
  step27 value = if value <= 0 then 1 else if value > 100 then step27 (value - 1) else 1 + step24 (value - 1) + step25 (value - 1) + step26 (value - 1)
  step28 value = if value <= 0 then 1 else if value > 100 then step28 (value - 1) else 1 + step25 (value - 1) + step26 (value - 1) + step27 (value - 1)
  step29 value = if value <= 0 then 1 else if value > 100 then step29 (value - 1) else 1 + step26 (value - 1) + step27 (value - 1) + step28 (value - 1)
  step30 value = if value <= 0 then 1 else if value > 100 then step30 (value - 1) else 1 + step27 (value - 1) + step28 (value - 1) + step29 (value - 1)
  step31 value = if value <= 0 then 1 else if value > 100 then step31 (value - 1) else 1 + step28 (value - 1) + step29 (value - 1) + step30 (value - 1)

main :: Effect Unit
main = do
  ref <- Ref.new 2
  s <- Ref.read ref
  logShow ((nested s).run 3)
