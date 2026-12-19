module Main where

import Prelude

import Effect (Effect)
import Effect.Ref as Ref
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Effect.Fiber (Exit)
import Iris.Effect (None)
import Iris.Effect.Environment as Environment

whenConfigured :: { enabled :: Boolean, value :: Int } -> Ref.Ref Int -> Eff None String Unit
whenConfigured configuration reference =
  when configuration.enabled (Eff.liftEffect (Ref.write configuration.value reference))

unlessConfigured :: { enabled :: Boolean, value :: Int } -> Ref.Ref Int -> Eff None String Unit
unlessConfigured configuration reference =
  unless configuration.enabled (Eff.liftEffect (Ref.write configuration.value reference))

failWhen :: Boolean -> Eff None String Unit
failWhen condition = when condition (Eff.fail "failure")

step :: Ref.Ref Int -> Int -> Eff None String Int
step reference limit = do
  current <- Eff.liftEffect (Ref.read reference)
  when (current < limit) (Eff.liftEffect (Ref.write (current + 1) reference))
  unless (current < limit) (Eff.liftEffect (Ref.write 0 reference))
  Eff.liftEffect (Ref.read reference)

run :: forall value. Eff None String value -> (Exit String value -> Effect Unit) -> Effect (Eff.Fiber String value)
run = Eff.run Environment.none
