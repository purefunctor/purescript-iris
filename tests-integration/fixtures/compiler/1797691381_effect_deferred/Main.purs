module Main (run, register) where

import Prelude

import Effect (Effect)
import Iris.Effect (None)
import Iris.Effect.Deferred as Deferred
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Effect.Fiber (Exit(..))

type Result = { won :: Boolean, lost :: Boolean, first :: Int, last :: Int, late :: Int }

waiters :: Eff None String Result
waiters = do
  gate <- Deferred.new
  let wait = Deferred.await gate
  first <- Eff.fork wait
  interrupted <- Eff.fork wait
  last <- Eff.fork wait
  Eff.kill interrupted
  won <- Deferred.complete gate 42
  lost <- Deferred.complete gate 99
  Eff.await interrupted >>= case _ of
    Cancelled -> pure unit
    _ -> Eff.fail "waiter survived"
  a <- Eff.join first
  b <- Eff.join last
  late <- wait
  pure { won, lost, first: a, last: b, late }

run :: (Exit String Result -> Effect Unit) -> Effect Unit
run report = void $ Eff.run waiters report

register :: (Effect Boolean -> Effect Unit) -> (Int -> Effect Unit) -> Effect Unit
register save report = void $ Eff.run setup (const (pure unit))
  where
  setup :: Eff None String Unit
  setup = do
    gate <- Deferred.new
    Eff.liftEffect (save (Deferred.completeEffect gate 42))
    let wait = Deferred.await gate >>= Eff.liftEffect <<< report
    _ <- Eff.fork wait
    wait
