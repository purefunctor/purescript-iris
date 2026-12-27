module Keys where

import Prelude

newtype Key = Key Int

derive instance Eq Key
derive instance Ord Key

newtype Flag = Flag Boolean

derive newtype instance Eq Flag
derive newtype instance Ord Flag

newtype Descending = Descending Int

derive instance Eq Descending

instance Ord Descending where
  compare (Descending left) (Descending right) = compare right left

newtype ReverseKey = ReverseKey Descending

derive instance Eq ReverseKey
derive instance Ord ReverseKey
