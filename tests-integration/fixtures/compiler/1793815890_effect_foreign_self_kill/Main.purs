module Main (insideCatch, beforeImmediateCallback, beforeSuspension) where

import Prelude

import Data.Either (Either(..))
import Data.Maybe (Maybe(..))
import Effect (Effect)
import Effect.Ref as Ref
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Effect.Fiber as Fiber
import Iris.Effect (None)
import Iris.Effect.Environment as Environment

type Report = String -> Effect Unit

foreign import later :: Effect Unit -> Effect Unit

say :: forall services. Report -> String -> Eff services String Unit
say report message = Eff.liftEffect (report message)

killSelf :: forall services. Eff.Fiber String Unit -> Eff services String Unit
killSelf fiber = Eff.liftEffect (void (Fiber.killFiber fiber (pure unit)))

withSelf :: Report -> (Eff.Fiber String Unit -> Eff None String Unit) -> Effect Unit
withSelf report body = void do
  Eff.launch { onUncaught: \failure -> report ("uncaught " <> failure) } Environment.none do
    self <- Eff.liftEffect (Ref.new Nothing)
    fiber <- Eff.fork do
      Eff.async \callback -> do
        later (callback (Right unit))
        pure (pure unit)
      found <- Eff.liftEffect (Ref.read self)
      case found of
        Just me -> body me
        Nothing -> say report "missing fiber"
    Eff.liftEffect (Ref.write (Just fiber) self)
    exit <- Eff.await fiber
    say report case exit of
      Fiber.Succeeded _ -> "succeeded"
      Fiber.Failed failure -> "failed " <> failure
      Fiber.Cancelled -> "cancelled"
      Fiber.Died _ -> "died"

insideCatch :: Report -> Effect Unit
insideCatch report = withSelf report \me -> do
  Eff.catch
    ( do
        say report "before kill"
        killSelf me
        say report "after kill"
    )
    \failure -> say report ("caught " <> failure)
  say report "after catch"

beforeImmediateCallback :: Report -> Effect Unit
beforeImmediateCallback report = withSelf report \me -> do
  say report "before kill"
  killSelf me
  value <- Eff.async \callback -> do
    callback (Right 5)
    pure (pure unit)
  say report ("after callback " <> show (value :: Int))

beforeSuspension :: Report -> Effect Unit
beforeSuspension report = withSelf report \me -> do
  killSelf me
  _ <- Eff.async \_ -> pure (say report "canceler")
  say report "resumed"
