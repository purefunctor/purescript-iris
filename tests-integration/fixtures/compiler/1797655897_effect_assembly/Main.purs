module Main (program, testProgram) where

import Prelude

import Iris.Effect (None, class Has, type (&))
import Iris.Effect.Assembly ((&))
import Iris.Effect.Assembly as Assembly
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Pool (Log, Pool(..), say)
import Pool as Pool

newtype Users = Users String

newtype Orders = Orders String

newtype Report = Report String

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

report :: forall services. Has (Users & Orders) services => Log -> Eff services String Report
report log = do
  Users fromUsers <- Eff.service @Users
  Orders fromOrders <- Eff.service @Orders
  pure (Report (fromUsers <> "+" <> fromOrders))

services log = Assembly.do
  Assembly.parallel (users log & orders log)
  Assembly.service (report log)

app log = Assembly.closed Assembly.do
  Assembly.resource (Pool.acquire log) (Pool.release log)
  services log

test log = Assembly.closed Assembly.do
  Assembly.provide (Pool "mock")
  services log

use :: forall services. Has Report services => Log -> Eff services String Unit
use log = do
  Report value <- Eff.service @Report
  say log ("report " <> value)

program :: Log -> Eff None String Unit
program log = Assembly.run (app log) (use log)

testProgram :: Log -> Eff None String Unit
testProgram log = Assembly.run (test log) (use log)
