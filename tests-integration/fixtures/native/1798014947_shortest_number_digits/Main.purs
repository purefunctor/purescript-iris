module Main where

import Prelude

import Data.Array (filter, range)
import Data.Foldable (traverse_)
import Data.Maybe (Maybe(..))
import Data.Number (fromString, infinity, nan)
import Data.Number.Format (toString)
import Effect (Effect)
import Effect.Console (log, logShow)

specials :: Array Number
specials = [ nan, infinity, -infinity, 0.0, -0.0 ]

notationBoundaries :: Array Number
notationBoundaries =
  [ 1.0e21, 999999999999999900000.0, 123456789012345680000.0, 0.000001, 9.999999999999997e-7, 1.0e-7, -1.5e-7 ]

rangeLimits :: Array Number
rangeLimits =
  [ 5.0e-324, 1.5e-323, 2.225073858507201e-308, 2.2250738585072014e-308, 1.7976931348623157e308 ]

unevenlySpacedPowersOfTwo :: Array Number
unevenlySpacedPowersOfTwo =
  [ 7.120236347223045e-307, 7.291122019556398e-304, 5.684341886080802e-14, 9007199254740992.0 ]

powerOfTen :: Int -> String
powerOfTen exponent
  | exponent < 0 = "1e" <> show exponent
  | otherwise = "1e+" <> show exponent

misprinted :: Int -> Boolean
misprinted exponent = map toString (fromString (powerOfTen exponent)) /= Just (powerOfTen exponent)

main :: Effect Unit
main = do
  traverse_ (log <<< toString) specials
  traverse_ (log <<< toString) notationBoundaries
  traverse_ (log <<< toString) rangeLimits
  traverse_ (log <<< toString) unevenlySpacedPowersOfTwo
  logShow (filter misprinted (range (-323) (-7) <> range 21 308))
