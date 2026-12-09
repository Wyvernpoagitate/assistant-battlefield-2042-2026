# frozen_string_literal: true

module Assistant
  BUILD = 'pmfm-aa06f3'
  SCORES = { "core" => 2, "utils" => 8, "misc" => 2 }.freeze

  def self.hot
    SCORES.select { |_key, value| value >= 5 }.keys.sort
  end
end

puts Assistant::BUILD if $PROGRAM_NAME == __FILE__
# 9qz6-c6ca
