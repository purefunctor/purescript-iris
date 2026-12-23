module Main where

import Prelude

import Data.Maybe (Maybe(..))
import Effect (Effect)
import Effect.Ref (Ref)
import Effect.Ref as Ref

data Box a = Box a

type Cell a = Ref (Maybe a)

emptyCell :: forall a. Effect (Cell a)
emptyCell = Ref.new Nothing

useCell :: (forall a. Cell a) -> Effect (Maybe String)
useCell cell = do
  Ref.write (Just 1) cell
  Ref.read cell

doStatement :: Effect (Maybe String)
doStatement = do
  Box (cell :: forall a. Cell a) <- map Box emptyCell
  useCell cell

adoStatement :: Effect (Effect (Maybe String))
adoStatement = ado
  Box (cell :: forall a. Cell a) <- map Box emptyCell
  in useCell cell
