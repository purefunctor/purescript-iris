module Inventory (Inventory, production, canShip) where

import Prelude

import Config (Config)
import Database (Database)
import Database as Database
import Iris.Effect (class Has)
import Iris.Effect.Build (Build)
import Iris.Effect.Build as Build
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff

newtype Inventory = Inventory Database

production :: forall r e. Has Config r => Build r e Inventory
production = Build.provide Database.live (Inventory <$> Eff.service @Database)

canShip :: forall r e. Has Inventory r => String -> Eff r e Boolean
canShip order = do
  Inventory database <- Eff.service @Inventory
  Eff.liftEffect (Database.isPaid database order)
