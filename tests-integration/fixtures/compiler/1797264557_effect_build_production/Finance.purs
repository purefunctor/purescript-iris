module Finance (Finance(..), production) where

import Prelude

import Database as Database
import Iris.Effect.Build (Build)
import Iris.Effect.Build as Build
import Iris.Effect.Eff as Eff

newtype Finance = Finance Int

production :: forall r e. Build r e Finance
production = Build.provide Database.live (Finance <$> Eff.service @Int)
