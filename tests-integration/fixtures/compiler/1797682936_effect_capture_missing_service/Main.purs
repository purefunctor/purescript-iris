module Main where

import Prelude

import Data.Newtype (class Newtype)
import Iris.Effect (class Has, Environment, type (&))
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff

newtype Pool = Pool String

newtype Metrics = Metrics Int

newtype Catalogue = Catalogue (Environment (Pool & Metrics))

derive instance Newtype Catalogue _

live :: forall services error. Has Pool services => Eff services error Catalogue
live = Catalogue <$> Eff.capture
