module Main where

import Prelude

import Data.Either (Either(..))
import Effect (Effect)
import Iris.Effect (class Has)
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff

newtype Offset = Offset Int

foreign import record :: Int -> Effect Int

foreign import later :: (Int -> Effect Unit) -> Effect Unit

pause :: forall services. Eff String services Int
pause = Eff.async \callback -> do
  later (callback <<< Right)
  pure (pure unit)

program :: forall services. Has Offset services => Eff String services Int
program = do
  Offset offset <- Eff.service @Offset
  first <- Eff.liftEffect (record offset)
  second <- pause
  if first > second then Eff.fail "first is larger"
  else pure (first + second)
