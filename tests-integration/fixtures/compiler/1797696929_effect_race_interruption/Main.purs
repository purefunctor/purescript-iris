module Main (duringStartup, beforeResume) where

import Prelude

import Effect (Effect)
import Effect.Exception (message, throw)
import Iris.Effect (None)
import Iris.Effect.Concurrent as Concurrent
import Iris.Effect.Deferred as Deferred
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Effect.Fiber (Exit(..))
import Iris.Effect.Time as Time

type Report = String -> Effect Unit

observe :: Eff None String Unit -> Report -> Effect Unit
observe action report = void $ Eff.run action case _ of
  Cancelled -> report "cancelled"
  Died defect -> report (message defect)
  _ -> report "unexpected"

duringStartup :: Report -> Effect Unit
duringStartup report = do
  let
    action = do
      parent <- Deferred.new
      racer <- Eff.fork do
        self <- Deferred.await parent
        let cleanup = Eff.liftEffect (report "cleanup" *> throw "startup")
        Concurrent.race (Eff.finally cleanup (Time.sleep 60000)) (Eff.kill self)
      _ <- Deferred.complete parent racer
      Eff.join racer
  observe action report

beforeResume :: Report -> Effect Unit
beforeResume = observe do
  gate <- Deferred.new
  let die = Deferred.await gate *> Eff.liftEffect (throw "winner")
  racer <- Eff.fork (Concurrent.race die (Time.sleep 60000))
  _ <- Deferred.complete gate unit
  Deferred.await gate
  Eff.kill racer
  Eff.join racer
