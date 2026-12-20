module Main (joinInterrupted, awaitInterrupted) where

import Prelude

import Effect (Effect)
import Effect.Exception (message, throw)
import Iris.Effect (None)
import Iris.Effect.Deferred as Deferred
import Iris.Effect.Eff (Eff, Fiber)
import Iris.Effect.Eff as Eff
import Iris.Effect.Fiber (Exit(..))

type Action = Eff None String Unit

type Report = String -> Effect Unit

describe :: Exit String Unit -> String
describe = case _ of
  Died defect -> message defect
  Cancelled -> "cancelled"
  Succeeded _ -> "done"
  Failed error -> error

interrupt :: (Fiber String Unit -> Action) -> Boolean -> Report -> Effect Unit
interrupt wait another report = void $ Eff.run program (report <<< describe)
  where
  program :: Action
  program = do
    gate <- Deferred.new
    child <- Eff.fork do
      Deferred.await gate
      Eff.liftEffect (report "throw" *> throw "boom")
    waiter <- Eff.fork (wait child)
    when another (void (Eff.fork (Eff.await child >>= Eff.liftEffect <<< report <<< describe)))
    _ <- Deferred.complete gate unit
    Deferred.await gate
    Eff.kill waiter
    Eff.await waiter >>= Eff.liftEffect <<< report <<< describe

joinInterrupted :: Boolean -> Report -> Effect Unit
joinInterrupted = interrupt Eff.join

awaitInterrupted :: Boolean -> Report -> Effect Unit
awaitInterrupted = interrupt (void <<< Eff.await)
