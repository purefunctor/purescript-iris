module Main where

import Prelude

import Data.Maybe (Maybe(..))
import Effect (Effect)
import Effect.Ref as Ref

data Box a = Box a

data Keeper = Keeper (forall t. Effect (Box (t -> Effect t)))

keepFirst :: forall t. Effect (Box (t -> Effect t))
keepFirst = do
  reference <- Ref.new Nothing
  pure (Box \value -> do
    stored <- Ref.read reference
    case stored of
      Nothing -> Ref.write (Just value) reference *> pure value
      Just first -> pure first)

useBoth :: Box (forall a. a -> Effect a) -> Effect String
useBoth (Box keep) = do
  _ <- keep 1
  keep "text"

result :: Effect String
result = case Keeper keepFirst of
  Keeper (keeper :: Effect (Box (forall a. a -> Effect a))) -> keeper >>= useBoth

quantified :: Effect String
quantified = case Keeper keepFirst of
  Keeper (keeper :: forall b. Effect (Box (forall a. a -> Effect a))) -> keeper >>= useBoth
