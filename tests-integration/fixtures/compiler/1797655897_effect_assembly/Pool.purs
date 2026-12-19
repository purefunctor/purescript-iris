module Pool (Pool(..), Log, acquire, release, say) where

import Prelude

import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff

newtype Pool = Pool String

type Log = String -> Eff () String Unit

say :: forall services. Log -> String -> Eff services String Unit
say log message = Eff.provide {} (log message)

acquire :: forall services. Log -> Eff services String Pool
acquire log = Pool "primary" <$ say log "open"

release :: forall services. Log -> Pool -> Eff services String Unit
release log _ = say log "close"
