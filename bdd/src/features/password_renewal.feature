Feature: Password Renewal
  As a user with an outdated password
  I want to renew my password
  So that I can access my user data

  Scenario: Successful password renewal and data retrieval
    Given the system is initialized
    And the database contains a user with outdated password
    When I authenticate with outdated password
    Then I should receive a password renewal required notification
    When I retrieve my user information
    Then the user role should be correct
    When I update my password
    Then I shouldn't get any errors
    When I authenticate with updated password
    Then I shouldn't receive a password renewal required notification