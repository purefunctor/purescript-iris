module Main where

import Prelude

import Data.Either (either)
import Data.Foldable (for_)
import Effect (Effect)
import Effect.Console (log, logShow)
import Effect.Exception (message, try)
import Effect.Ref as Ref
import Effect.Unsafe (unsafePerformEffect)

traced :: forall a. String -> a -> a
traced label value = unsafePerformEffect (log label $> value)

ordered :: Int -> Int
ordered seed = later + earlier
  where
  later = let offset = 0 in traced "later" (seed + helper offset)
  earlier = let offset = 1 in traced "earlier" (seed * 2 + helper offset)
  helper value = if value > 5 then later + earlier else value

mutual :: Int -> Int
mutual seed = first
  where
  first = (\offset -> traced "first" (offset + second)) seed
  second = (\offset -> traced "second" (offset + first)) seed

type Parity = { even :: Int -> Boolean, odd :: Int -> Boolean, nested :: { zero :: Boolean } }

parity :: Boolean -> Parity
parity zero = operations
  where
  operations =
    { even: \value -> if value == 0 then operations.nested.zero else operations.odd (value - 1)
    , odd: \value -> if value == 0 then not zero else operations.even (value - 1)
    , nested: { zero }
    }

main :: Effect Unit
main = do
  seed <- Ref.new 1
  value <- Ref.read seed
  logShow (ordered value)
  outcome <- try (pure unit >>= \_ -> logShow (mutual value))
  log (either message (const "initialized") outcome)

  flag <- Ref.new true
  for_ [ 10, 11, 12 ] \count -> do
    zero <- Ref.read flag
    logShow ((parity zero).even count)
    Ref.write (not zero) flag
