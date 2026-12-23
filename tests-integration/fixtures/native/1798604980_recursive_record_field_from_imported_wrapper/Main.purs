module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log, logShow)
import Effect.Ref as Ref
import Effect.Unsafe (unsafePerformEffect)
import Wrap (wrap)

traced :: forall a. String -> a -> a
traced label value = unsafePerformEffect (log label $> value)

make :: Int -> Int
make seed = first.run 2
  where
  first = { run: wrap (\value -> second.run value), last: traced "first" seed }
  second =
    { run: \value -> if value <= 0 then second.last else first.run (value - 1)
    , last: traced "second" (seed + 1)
    }

main :: Effect Unit
main = do
  seed <- Ref.new 3 >>= Ref.read
  logShow (make seed)
