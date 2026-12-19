module Main (runLowered, runGeneric) where

import Prelude

import Data.Either (Either(..))
import Effect (Effect)
import Iris.Effect (class Has)
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Effect.Fiber (Exit)
import Iris.Effect.Environment as Environment

newtype Offset = Offset Int

foreign import record :: Int -> Effect Int

foreign import later :: (Int -> Effect Unit) -> Effect Unit

foreign import complete :: Int -> Effect Unit

pause :: forall services. Eff services String Int
pause = Eff.async \callback -> do
  later (callback <<< Right)
  pure (pure unit)

lowered :: forall services. Has Offset services => Eff services String Unit
lowered = do
  Offset offset <- Eff.service @Offset
  first <- Eff.liftEffect (record (offset + 1))
  second <- Eff.liftEffect (record (first + 1))
  third <- pause
  fourth <- Eff.liftEffect (record (second + third))
  Eff.liftEffect (complete fourth)

generic :: forall monad. Monad monad => (Int -> monad Int) -> monad Int -> (Int -> monad Unit) -> monad Unit
generic step suspend finish = do
  first <- step 4
  second <- step (first + 1)
  third <- suspend
  fourth <- step (second + third)
  finish fourth

runLowered :: (Exit String Unit -> Effect Unit) -> Effect (Eff.Fiber String Unit)
runLowered = Eff.run (Environment.singleton (Offset 3)) lowered

runGeneric :: (Exit String Unit -> Effect Unit) -> Effect (Eff.Fiber String Unit)
runGeneric = Eff.run Environment.none (generic (Eff.liftEffect <<< record) pause (Eff.liftEffect <<< complete))
