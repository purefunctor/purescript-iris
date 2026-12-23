module Main where

import Prelude

import Data.Maybe (Maybe(..))
import Effect (Effect)
import Effect.Ref as Ref

data Box a = Box a

keepFirst :: forall t. Unit -> Effect (Box (t -> Effect t))
keepFirst _ = do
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
result
  | (keeper :: Effect (Box (forall a. a -> Effect a))) <- keepFirst unit = keeper >>= useBoth
  | otherwise = pure "otherwise"
