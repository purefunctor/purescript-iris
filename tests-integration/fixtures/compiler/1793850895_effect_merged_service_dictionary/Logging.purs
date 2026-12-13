module Logging (Logger(..), logLine) where

import Prelude

import Effect (Effect)
import Iris.Effect (class Has)
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff

newtype Logger = Logger (String -> Effect Unit)

logLine :: forall services error. Has Logger services => String -> Eff services error Unit
logLine message = do
  Logger write <- Eff.service @Logger
  Eff.liftEffect (write message)
