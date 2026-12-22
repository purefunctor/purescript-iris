module Main where

import Prelude

import Data.Either (either)
import Effect (Effect)
import Effect.Console (log, logShow)
import Effect.Exception (message, throw, try)
import Effect.Ref as Ref
import Effect.Unsafe (unsafePerformEffect)

traced :: forall a. String -> a -> a
traced label value = unsafePerformEffect (log label $> value)

type Counter = { step :: Int -> Int, limit :: Int, bounds :: { low :: Int, clamp :: Int -> Int } }

counter :: Int -> Counter
counter seed = self
  where
  self =
    { step: \value -> if value >= self.limit then self.bounds.clamp value else self.step (value + 1)
    , limit: traced "limit" (seed * 2)
    , bounds:
        { low: traced "low" (seed + 1)
        , clamp: \value -> value - self.bounds.low
        }
    }

failing :: Int -> { run :: Int -> Int, limit :: Int }
failing seed = self
  where
  self =
    { run: \value -> if value > self.limit then value else self.run (value + seed)
    , limit: unsafePerformEffect (throw "limit failed")
    }

main :: Effect Unit
main = do
  seed <- Ref.new 3 >>= Ref.read
  let result = counter seed
  logShow (result.step 0)
  logShow (result.step 1)
  outcome <- try (pure unit >>= \_ -> logShow ((failing seed).run 0))
  log (either message (const "ok") outcome)
