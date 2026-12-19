module Main (runOrdered, provided) where

import Prelude

import Effect (Effect)
import Iris.Effect (class Has)
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Effect.Environment as Environment

newtype Counter = Counter Int

foreign import step :: String -> Int -> Effect Int

foreign import complete :: Int -> Effect Unit

foreign import failure :: String -> Effect Unit

foreign import mark :: forall value. String -> value -> value

throughMonad :: forall monad. Monad monad => monad Int -> monad Int
throughMonad action = do
  value <- action
  pure (value * 3)

program :: forall services. Has Counter services => Int -> Eff services String Int
program input = do
  Counter offset <- Eff.service @Counter
  first <- Eff.liftEffect (step "first" input)
  adjusted <- throughMonad (pure (first + offset))
  result <- (\left right -> left - right)
    <$> Eff.liftEffect (step "left" adjusted)
    <*> Eff.liftEffect (step "right" offset)
  if result > 0 then pure result
  else Eff.fail "negative result"

runOrdered :: Unit -> Effect Unit
runOrdered _ = do
  let
    environment = mark "environment" (Environment.singleton (Counter 7))
    stored = mark "program" { action: program 11 }
  _ <- Eff.launch { onUncaught: failure } environment do
    result <- stored.action
    Eff.liftEffect (complete result)
  pure unit

provided :: Effect Unit
provided = do
  _ <- Eff.launch { onUncaught: failure } Environment.none do
    result <- Eff.provide (Environment.singleton (Counter 3)) (program 5)
    Eff.liftEffect (complete result)
  pure unit
