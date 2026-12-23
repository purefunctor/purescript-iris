module Main where

import Prelude

import Effect (Effect)
import Effect.Ref (Ref)
import Effect.Ref as Ref

data Cell a = Cell a

data Pair a b = Pair a b

equation = \cell@(Cell _) ->
  let
    match :: Pair (Cell _) (Cell _) -> Int
    match (Pair (_ :: forall a. Cell a) sibling) = case sibling of
      Cell _ -> 1
  in
    match (Pair cell cell)

branch = \cell@(Cell _) -> case Pair cell cell of
  Pair (_ :: forall a. Cell a) sibling -> case sibling of
    Cell _ -> 1

letPattern = \cell@(Cell _) ->
  let (Pair (_ :: forall a. Cell a) sibling) = Pair cell cell
  in case sibling of
    Cell _ -> 1

lambda = \cell@(Cell _) ->
  ( \(Pair (_ :: forall a. Cell a) sibling) -> case sibling of
      Cell _ -> 1
  ) (Pair cell cell)

letExpression :: Effect (Array Int)
letExpression = do
  let (make :: forall a. Unit -> Effect (Ref (Array a))) = \_ -> Ref.new []
  ref <- make unit
  Ref.write [ 1 ] ref
  Ref.read ref
