module Iris.Effect.Deferred
  ( Deferred
  , new
  , complete
  , completeEffect
  , await
  ) where

import Prelude

import Data.Either (Either(..))
import Data.List (List(..))
import Data.Map (Map)
import Data.Map as Map
import Effect (Effect, untilE)
import Effect.Ref (Ref)
import Effect.Ref as Ref
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff

data State value = Waiting Number (Map Number (value -> Effect Unit)) | Ready value

newtype Deferred value = Deferred (Ref (State value))

new :: forall services error value. Eff services error (Deferred value)
new = Eff.liftEffect (Deferred <$> Ref.new (Waiting 0.0 Map.empty))

complete :: forall services error value. Deferred value -> value -> Eff services error Boolean
complete deferred value = Eff.liftEffect (completeEffect deferred value)

completeEffect :: forall value. Deferred value -> value -> Effect Boolean
completeEffect (Deferred state) value = Ref.read state >>= case _ of
  Ready _ -> pure false
  Waiting _ waiters -> do
    Ref.write (Ready value) state
    pending <- Ref.new (Map.values waiters)
    untilE do
      Ref.read pending >>= case _ of
        Nil -> pure true
        Cons resume rest -> do
          Ref.write rest pending
          resume value
          pure false
    pure true

await :: forall services error value. Deferred value -> Eff services error value
await (Deferred state) = Eff.async \callback -> do
  Ref.read state >>= case _ of
    Ready value -> do
      callback (Right value)
      pure (pure unit)
    Waiting next waiters -> do
      Ref.write (Waiting (next + 1.0) (Map.insert next (callback <<< Right) waiters)) state
      pure $ Eff.liftEffect $ Ref.modify_
        ( case _ of
            Waiting count remaining -> Waiting count (Map.delete next remaining)
            ready -> ready
        )
        state
