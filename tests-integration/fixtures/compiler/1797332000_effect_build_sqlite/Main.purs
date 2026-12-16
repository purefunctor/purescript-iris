module Main (checkout) where

import Prelude

import Config (Config(..), DatabaseLocation)
import Control.Parallel.Class (parallel, sequential)
import Finance (Finance)
import Finance as Finance
import Inventory (Inventory)
import Inventory as Inventory
import Iris.Effect (class Has)
import Iris.Effect.Build (Build)
import Iris.Effect.Build as Build
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff

application :: forall r e. Has Config r => Build r e { finance :: Finance, inventory :: Inventory }
application = sequential ado
  finance <- parallel Finance.production
  inventory <- parallel Inventory.production
  in { finance, inventory }

checkout :: DatabaseLocation -> String -> Eff () String Boolean
checkout databaseLocation order = Eff.provide { settings: Config { databaseLocation } } do
  Build.run application do
    paid <- Inventory.canShip order
    when paid (Eff.fail "Already paid")
    Finance.markPaid order
    Inventory.canShip order
