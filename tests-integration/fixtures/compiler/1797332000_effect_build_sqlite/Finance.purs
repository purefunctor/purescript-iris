module Finance (Finance, production, markPaid) where

import Prelude

import Config (Config)
import Database (Database)
import Database as Database
import Iris.Effect (class Has)
import Iris.Effect.Build (Build)
import Iris.Effect.Build as Build
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff

newtype Finance = Finance Database

production :: forall r e. Has Config r => Build r e Finance
production = Build.provide Database.live (Finance <$> Eff.service @Database)

markPaid :: forall r e. Has Finance r => String -> Eff r e Unit
markPaid order = do
  Finance database <- Eff.service @Finance
  Eff.liftEffect (Database.markPaid database order)
