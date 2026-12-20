module Iris.Effect.Time (sleep, timeout) where

import Prelude

import Data.Either (Either(..))
import Data.Maybe (Maybe(..))
import Effect (Effect)
import Iris.Effect.Concurrent as Concurrent
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff

foreign import startTimer :: Int -> Effect Unit -> Effect (Effect Unit)

sleep :: forall services error. Int -> Eff services error Unit
sleep milliseconds = Eff.async \callback -> do
  cancel <- startTimer milliseconds (callback (Right unit))
  pure (Eff.liftEffect cancel)

timeout ::
  forall services error value. Int -> Eff services error value -> Eff services error (Maybe value)
timeout milliseconds action = Concurrent.race (Nothing <$ sleep milliseconds) (Just <$> action)
