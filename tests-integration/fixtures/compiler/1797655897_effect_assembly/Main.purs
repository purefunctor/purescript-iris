module Main (runProgram, runTestProgram) where

import Prelude

import Effect (Effect)
import Iris.Effect (None, class Has, type (&))
import Iris.Effect.Assembly ((&))
import Iris.Effect.Assembly as Assembly
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Effect.Fiber (Exit(..))
import Pool (Log, Pool(..), say)
import Pool as Pool

newtype Users = Users String

newtype Orders = Orders String

newtype Summary = Summary String

type Report = String -> Effect Unit

users :: forall services. Has Pool services => Log -> Eff services String Users
users log = do
  Pool pool <- Eff.service @Pool
  say log ("users " <> pool)
  pure (Users pool)

orders :: forall services. Has Pool services => Log -> Eff services String Orders
orders log = do
  Pool pool <- Eff.service @Pool
  say log ("orders " <> pool)
  pure (Orders pool)

summary :: forall services. Has (Users & Orders) services => Log -> Eff services String Summary
summary log = do
  Users fromUsers <- Eff.service @Users
  Orders fromOrders <- Eff.service @Orders
  pure (Summary (fromUsers <> "+" <> fromOrders))

services log = Assembly.do
  Assembly.parallel (users log & orders log)
  Assembly.service (summary log)

app log = Assembly.closed Assembly.do
  Assembly.resource (Pool.acquire log) (Pool.release log)
  services log

test log = Assembly.closed Assembly.do
  Assembly.provide (Pool "mock")
  services log

use :: forall services. Has Summary services => Log -> Eff services String Unit
use log = do
  Summary value <- Eff.service @Summary
  say log ("report " <> value)

program :: Log -> Eff None String Unit
program log = Assembly.run (app log) (use log)

testProgram :: Log -> Eff None String Unit
testProgram log = Assembly.run (test log) (use log)

logTo :: Report -> Log
logTo reportEvent message = Eff.liftEffect (reportEvent message)

describeExit :: forall error value. Exit error value -> String
describeExit = case _ of
  Succeeded _ -> "Succeeded"
  Failed _ -> "Failed"
  Cancelled -> "Cancelled"
  Died _ -> "Died"

runReported :: Report -> (Log -> Eff None String Unit) -> Effect Unit
runReported reportEvent start = do
  _ <- Eff.run (start (logTo reportEvent)) \exit -> reportEvent (describeExit exit)
  pure unit

runProgram :: Report -> Effect Unit
runProgram reportEvent = runReported reportEvent program

runTestProgram :: Report -> Effect Unit
runTestProgram reportEvent = runReported reportEvent testProgram
