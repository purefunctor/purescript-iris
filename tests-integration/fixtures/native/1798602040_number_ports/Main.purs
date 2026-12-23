module Main where

import Prelude

import Data.Int as Int
import Data.Number as Number
import Data.Number.Format (exponential, fixed, precision, toString, toStringWith)
import Effect (Effect)
import Effect.Console (log)

main :: Effect Unit
main = do
  log (show (Number.fromString "3.25") <> show (Number.fromString "  -1e3xyz") <> show (Number.fromString ".5") <> show (Number.fromString "abc") <> show (Number.fromString "Infinity") <> show (Number.fromString "1e") <> show (Number.fromString "0x10"))
  log (show (Number.floor 2.7) <> show (Number.ceil (-2.2)) <> show (Number.round 2.5) <> show (Number.round (-2.5)) <> show (Number.round (-0.4)) <> show (Number.trunc (-3.9)))
  log (show (Number.abs (-4.0)) <> show (Number.sqrt 2.0) <> show (Number.pow 2.0 0.5) <> show (Number.remainder 5.5 2.0) <> show (Number.remainder (-5.5) 2.0))
  log (show (Number.sign (-3.0)) <> show (Number.sign 0.0) <> show (Number.max 1.0 Number.nan) <> show (Number.min (-1.0) 3.0) <> show (Number.isNaN Number.nan) <> show (Number.isFinite Number.infinity))
  log (show (Number.sin 1.0) <> " " <> show (Number.cos 1.0) <> " " <> show (Number.atan2 1.0 2.0) <> " " <> show (Number.exp 1.0) <> " " <> show (Number.log 10.0))
  log (toStringWith (fixed 2) 3.14159 <> " " <> toStringWith (fixed 0) 0.5 <> " " <> toStringWith (fixed 0) 2.5 <> " " <> toStringWith (fixed 1) 0.05 <> " " <> toStringWith (fixed 3) (-0.0004) <> " " <> toStringWith (fixed 2) 1.005 <> " " <> toStringWith (fixed 1) 0.006)
  log (toStringWith (precision 3) 123456.0 <> " " <> toStringWith (precision 4) 0.000012345 <> " " <> toStringWith (precision 2) 9.99 <> " " <> toStringWith (precision 5) 1.5 <> " " <> toStringWith (precision 1) 0.0)
  log (toStringWith (exponential 2) 12345.678 <> " " <> toStringWith (exponential 0) 0.00015 <> " " <> toStringWith (exponential 3) (-1.0) <> " " <> toStringWith (exponential 1) 9.96)
  log (toString 0.1 <> " " <> toString 1.0e21 <> " " <> toString (-1.5e-7) <> " " <> toStringWith (fixed 2) 1.0e22)
  log (show (Int.floor 2.9) <> show (Int.round (-2.5)) <> show (Int.ceil 1.1) <> show (Int.floor 1.0e20) <> show (Int.toNumber 3))
  log (show (Number.pow 2.0 (-24.0)) <> " " <> show (Number.pow 2.0 (-30.0)) <> " " <> show (Number.pow 2.0 60.0) <> " " <> show (Number.pow 2.0 (-50.0)) <> " " <> show (Number.pow 2.0 (-100.0)) <> " " <> show (Number.pow 2.0 100.0) <> " " <> show 5.0e-324 <> " " <> show 1.7976931348623157e308 <> " " <> show 9.999999999999999e22)
