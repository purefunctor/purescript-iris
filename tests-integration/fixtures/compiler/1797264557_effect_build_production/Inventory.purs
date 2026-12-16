module Inventory (Inventory(..), production, replica) where

import Prelude

import Database as Database
import Iris.Effect.Build (Build)
import Iris.Effect.Build as Build
import Iris.Effect.Eff as Eff

newtype Inventory = Inventory Int

production :: forall r e. Build r e Inventory
production = Build.provide Database.live (Inventory <$> Eff.service @Int)

replica :: forall r e. Build r e Inventory
replica = Build.provide Database.replica (Inventory <$> Eff.service @Int)
