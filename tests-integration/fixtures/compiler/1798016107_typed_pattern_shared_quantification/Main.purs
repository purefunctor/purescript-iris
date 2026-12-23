module Main where

import Data.Maybe (Maybe(..))
import Data.Show (class Show, show)

type Specialised = forall b. Int -> b -> String

showFirst :: forall a b. Show a => a -> b -> String
showFirst value _ = show value

emptyArray :: Array Int
emptyArray = case [] of
  (values :: forall a. Array a) -> values

wildcard :: Int -> Int
wildcard value = case Nothing, value of
  (_ :: forall a. Maybe a), 0 -> 1
  (_ :: Maybe _), _ -> 2

fallback :: Int -> String
fallback value = case showFirst, value of
  (function :: Specialised), 0 -> function 1 true
  _, _ -> "fallback"

equation :: (forall a. Maybe a) -> Int -> Int
equation (_ :: forall a. Maybe a) 0 = 1
equation (_ :: Maybe _) _ = 2

equations :: Array Int
equations = [equation Nothing 0, equation Nothing 1]

letPattern :: Array Int
letPattern =
  let (values :: forall a. Array a) = []
  in values

namedEquation :: (forall a. Maybe a) -> Int -> Int
namedEquation named@(_ :: forall a. Maybe a) 0 = 1
namedEquation (_ :: Maybe _) _ = 2

namedEquations :: Array Int
namedEquations = [namedEquation Nothing 0, namedEquation Nothing 1]

laterColumn :: Int -> (forall a. Maybe a) -> Int
laterColumn 0 (_ :: forall a. Maybe a) = 1
laterColumn _ (_ :: Maybe _) = 2

laterColumns :: Array Int
laterColumns = [laterColumn 0 Nothing, laterColumn 1 Nothing]

polymorphicSibling :: (forall a. Array a) -> Int -> Array Int
polymorphicSibling (values :: forall a. Array a) 0 = values
polymorphicSibling values _ = values

polymorphicSiblings :: Array (Array Int)
polymorphicSiblings = [polymorphicSibling [] 0, polymorphicSibling [] 1]
