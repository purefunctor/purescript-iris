module Main (run) where

import Prelude

import Data.Either (Either(..))
import Effect (Effect)
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Effect (None)
import Iris.Effect.Environment as Environment

type Report = String -> Effect Unit

describe :: Either String Int -> String
describe = case _ of
  Left error -> "failed " <> error
  Right value -> "succeeded " <> show value

guarded :: Eff None String Unit -> Eff None String Int -> Eff None String (Either String Int)
guarded release body = Eff.attempt (Eff.bracket (pure unit) (\_ -> release) (\_ -> body))

program :: Report -> Eff None String Unit
program report = do
  releaseFailed <- guarded (Eff.fail "release") (pure 1)
  report' ("release fails: " <> describe releaseFailed)
  bodyFailed <- guarded (pure unit) (Eff.fail "body")
  report' ("body fails: " <> describe bodyFailed)
  bothFailed <- guarded (Eff.fail "release") (Eff.fail "body")
  report' ("both fail: " <> describe bothFailed)
  neitherFailed <- guarded (pure unit) (pure 2)
  report' ("neither fails: " <> describe neitherFailed)
  where
  report' message = Eff.liftEffect (report message)

run :: Report -> Effect Unit
run report = void do
  Eff.launch { onUncaught: \error -> report ("uncaught " <> error) } Environment.none (program report)
