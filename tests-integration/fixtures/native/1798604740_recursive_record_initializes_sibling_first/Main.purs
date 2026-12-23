module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log, logShow)
import Effect.Ref as Ref
import Effect.Unsafe (unsafePerformEffect)

traced :: forall a. String -> a -> a
traced label value = unsafePerformEffect (log label $> value)

make :: Int -> Int
make seed = first.run 3
  where
  first =
    let
      start = seed
    in
      { before: traced "first before" start
      , shared: second.run
      , after: traced "first after" start
      , run: \value -> if value == 0 then first.before + first.after else second.run (value - 1)
      }
  second =
    { offset: traced "second" (seed * 2)
    , run: \value -> if value == 0 then second.offset else first.shared (value - 1) + first.run 0
    }

main :: Effect Unit
main = do
  seed <- Ref.new 2 >>= Ref.read
  logShow (make seed)
