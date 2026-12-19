module Main (run) where

import Prelude

import Data.Either (Either(..))
import Effect (Effect)
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Effect.Fiber (Exit(..))
import Iris.Effect (None)
import Iris.Effect.Environment as Environment

type Report = String -> Effect Unit

newtype OuterError = OuterError Int

foreign import setTimeout :: Int -> Effect Unit -> Effect Int

foreign import clearTimeout :: Int -> Effect Unit

delay :: forall error. Int -> Eff None error Unit
delay milliseconds = Eff.async \callback -> do
  identifier <- setTimeout milliseconds (callback (Right unit))
  pure (Eff.liftEffect (clearTimeout identifier))

describe :: Either String Int -> String
describe = case _ of
  Left error -> "failed " <> error
  Right value -> "succeeded " <> show value

describeExit :: forall error value. Exit error value -> String
describeExit = case _ of
  Cancelled -> "cancelled"
  Failed _ -> "failed"
  Succeeded _ -> "succeeded"
  Died _ -> "died"

innerRelease :: Eff None String Int
innerRelease = Eff.bracket (pure unit) (\_ -> Eff.fail "release") \_ -> delay 1000 *> pure 9

innerCanceler :: Eff None String Int
innerCanceler = Eff.async \_ -> pure (Eff.fail "cleanup")

children :: Report -> Eff None String Int
children report = do
  _ <- Eff.fork (Eff.fail "detached child failure")
  failing <- Eff.fork (delay 10 *> Eff.fail "joined child failure")
  succeeding <- Eff.fork (delay 10 *> pure 5)
  guarded <- Eff.fork innerRelease
  delay 20
  Eff.kill guarded
  joinedFailing <- Eff.attempt (Eff.join failing)
  joinedSucceeding <- Eff.attempt (Eff.join succeeding)
  joining <- Eff.fork (Eff.attempt (Eff.join guarded))
  joinedGuarded <- Eff.await joining
  Eff.liftEffect (report (describe joinedFailing <> ", " <> describe joinedSucceeding <> ", " <> describeExit joinedGuarded))
  Eff.fail "parent failure"

program :: Report -> Eff None OuterError Unit
program report = do
  mapped <- Eff.fork (Eff.catch innerRelease \_ -> Eff.fail (OuterError 1))
  cancelled <- Eff.fork (Eff.catch innerCanceler \_ -> Eff.fail (OuterError 2))
  delay 20
  Eff.kill mapped
  Eff.kill cancelled
  joinedMapped <- Eff.await mapped
  joinedCancelled <- Eff.await cancelled
  Eff.liftEffect (report (describeExit joinedMapped <> ", " <> describeExit joinedCancelled))
  _ <- Eff.catch (children report) \error -> do
    Eff.liftEffect (report ("caught " <> error))
    Eff.fail (OuterError 99)
  pure unit

run :: Report -> Effect Unit
run report = void do
  Eff.launch { onUncaught: \(OuterError code) -> report ("uncaught " <> show code) } Environment.none (program report)
