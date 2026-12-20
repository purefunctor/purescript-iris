module Iris.Effect.Concurrent (race) where

import Prelude

import Effect.Exception (throwException)
import Effect.Ref as Ref
import Iris.Effect.Deferred as Deferred
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Effect.Fiber as Fiber

race ::
  forall services error value.
  Eff services error value -> Eff services error value -> Eff services error value
race left right = Eff.supervise do
  leftFiber <- Eff.fork left
  rightFiber <- Eff.fork right
  winner <- Deferred.new
  onCancel <- Eff.liftEffect (Ref.new (pure unit))
  let
    preserveDefect consume = consume >>= case _ of
      Fiber.Died defect -> throwException defect
      _ -> pure unit
    settle consume = do
      won <- Deferred.completeEffect winner consume
      when won (Ref.write (preserveDefect consume) onCancel)
  Eff.finally (Eff.liftEffect (join (Ref.read onCancel))) do
    _ <- Eff.liftEffect (Fiber.watchFiber leftFiber settle)
    _ <- Eff.liftEffect (Fiber.watchFiber rightFiber settle)
    consume <- Deferred.await winner
    Eff.liftEffect (Ref.write (pure unit) onCancel)
    Eff.liftEffect consume >>= Eff.fromExit
