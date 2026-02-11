Feature: Password login fail timeout
  As a user who got password login timeout because of maximal amount of failed attempts
  I want to authenticate after it passes
  So that I can access my user data

  Scenario: Password login fail timeout and data retrieval
    Given the system is initialized
    And the database contains test data
    When I authenticate with wrong password 4 times
    Then I should have password login timeout
    When I try to authenticate again right after
    Then I should have password login timeout as well
    When the timeout has passed
    And I authenticate with correct password
    And I retrieve my user information
    Then the user role should be correct