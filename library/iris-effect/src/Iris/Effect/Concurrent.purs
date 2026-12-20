module Iris.Effect.Concurrent (race) where

import Prelude

import Data.Maybe (Maybe(..))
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
  pendingDefect <- Eff.liftEffect (Ref.new Nothing)
  let
    settle exit = do
      won <- Deferred.completeEffect winner exit
      case exit of
        Fiber.Died defect
          | won -> Ref.write (Just defect) pendingDefect
          | otherwise -> throwException defect
        _ -> pure unit
    subscribe = Eff.liftEffect do
      detachLeft <- Fiber.joinFiber leftFiber settle
      detachRight <- Fiber.joinFiber rightFiber settle
      pure (detachLeft *> detachRight)
    release unsubscribe = Eff.liftEffect do
      unsubscribe
      Ref.read pendingDefect >>= case _ of
        Just defect -> throwException defect
        Nothing -> pure unit
  Eff.bracket subscribe release \_ -> do
    exit <- Deferred.await winner
    Eff.liftEffect (Ref.write Nothing pendingDefect)
    Eff.fromExit exit
