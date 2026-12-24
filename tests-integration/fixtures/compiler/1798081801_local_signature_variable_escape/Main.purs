module Main where

import Prelude

import Data.Maybe (Maybe(..))
import Effect (Effect)
import Effect.Ref (Ref)
import Effect.Ref as Ref

foreign import newRef :: forall a. a -> Ref a

corrupt :: (forall a. Ref (Maybe a)) -> Effect Unit
corrupt cell = Ref.write (Just 1) cell

statement :: Effect Unit
statement = do
  cell <- Ref.new Nothing
  let
    poly :: forall a. Ref (Maybe a)
    poly = cell
  corrupt poly

localName :: Effect Unit
localName = corrupt poly
  where
  cell = newRef Nothing

  poly :: forall a. Ref (Maybe a)
  poly = cell

lambda :: Effect Unit
lambda = (\cell -> let
  poly :: forall a. Unit -> Ref (Maybe a)
  poly _ = cell
  in corrupt (poly unit)) (newRef Nothing)

nested :: forall a. a -> Effect Unit
nested _ = corrupt poly
  where
  record = { cell: newRef Nothing }

  poly :: forall b. Ref (Maybe b)
  poly = record.cell

recordPun :: Effect Unit
recordPun = corrupt poly
  where
  { cell } = { cell: newRef Nothing }
  record = { cell }

  poly :: forall a. Ref (Maybe a)
  poly = record.cell

validOuterVariable :: forall a. a -> Effect Unit
validOuterVariable value = store unit
  where
  cell = newRef Nothing

  store :: forall b. b -> Effect Unit
  store _ = Ref.write (Just value) cell

wildcardSignature :: Effect Unit
wildcardSignature = corrupt poly
  where
  cell :: Ref (Maybe _)
  cell = newRef Nothing

  poly :: forall a. Ref (Maybe a)
  poly = cell

annotatedValue :: Effect Unit
annotatedValue = corrupt poly
  where
  cell = newRef Nothing

  poly = cell :: forall a. Ref (Maybe a)
