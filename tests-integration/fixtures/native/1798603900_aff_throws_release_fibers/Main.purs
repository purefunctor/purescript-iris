module Main where

import Prelude

import Control.Monad.Error.Class (catchError, throwError)
import Data.Either (Either(..))
import Data.Maybe (Maybe(..))
import Data.Traversable (traverse_)
import Effect (Effect)
import Effect.Aff (Aff, attempt, effectCanceler, error, killFiber, launchAff, launchAff_, makeAff, nonCanceler)
import Effect.Class (liftEffect)
import Effect.Console (log)
import Effect.Exception (Error, message, throw, try)
import Effect.Ref as Ref
import Partial.Unsafe (unsafeCrashWith)

describe :: forall a. String -> Either Error a -> Effect Unit
describe name = case _ of
  Left failure -> log (name <> " threw " <> message failure)
  Right _ -> log (name <> " returned")

crash :: forall a b. String -> a -> b
crash name _ = unsafeCrashWith ("crash in " <> name)

nested :: Int -> Aff Int
nested 0 = throwError (error "bottom")
nested depth = do
  below <- nested (depth - 1)
  liftEffect (log ("frame " <> show depth))
  pure (below + 1)

main :: Effect Unit
main = do
  launchAff_ do
    attempt (nested 20) >>= describe "nested" >>> liftEffect
    attempt (liftEffect (throw "lifted")) >>= describe "effect" >>> liftEffect
    attempt (pure unit >>= crash "bind") >>= describe "bind" >>> liftEffect
    attempt (makeAff (crash "registration")) >>= describe "registration" >>> liftEffect

  registering <- Ref.new Nothing
  gate <- Ref.new (pure unit)
  pending <- launchAff do
    makeAff \resume -> do
      Ref.write (resume (Right unit)) gate
      pure (effectCanceler (log "gate canceled"))
    makeAff \_ -> do
      Ref.read registering >>= traverse_ \target ->
        launchAff_ do
          attempt (killFiber (error "killed while registering") target)
            >>= describe "kill while registering" >>> liftEffect
      pure nonCanceler
  Ref.write (Just pending) registering
  try (join (Ref.read gate)) >>= describe "gate"
  Ref.write Nothing registering
  Ref.write (pure unit) gate

  handled <- try (launchAff_ (catchError (throwError (error "first")) (crash "handler")))
  describe "handler" handled
