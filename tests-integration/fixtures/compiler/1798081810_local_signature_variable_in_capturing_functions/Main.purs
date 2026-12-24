module Main where

import Data.Maybe (Maybe(..))
import Effect.Ref (Ref)

foreign import newRef :: forall a. a -> Ref a
foreign import exchange :: forall a. Ref (Maybe a) -> a -> a

capturedCell = { first: swap 1, second: swap "text" }
  where
  cell = newRef Nothing
  swapCell value = exchange cell value

  swap :: forall a. a -> a
  swap value = swapCell value

capturedThroughFunction = { first: swap 1, second: swap "text" }
  where
  cell = newRef Nothing
  getCell _ = cell
  swapCell value = exchange (getCell 0) value

  swap :: forall a. a -> a
  swap value = swapCell value

capturedArgument cell = { first: swap 1, second: swap "text" }
  where
  swapCell value = exchange cell value

  swap :: forall a. a -> a
  swap value = swapCell value

capturedInRecursion = { first: swap 1, second: swap "text" }
  where
  cell = newRef Nothing
  first again value = if again then second false value else value
  second again value = if again then first false value else exchange cell value

  swap :: forall a. a -> a
  swap value = first true value

enclosingFunction = { first: outer (newRef Nothing) }
  where
  outer cell = { first: swap 1, second: swap "text" }
    where
    swap :: forall a. a -> a
    swap value = exchange cell value
