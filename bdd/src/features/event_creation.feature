Feature: Event Creation
  As an authenticated user
  I want to get user data
  So that I can manage my event portfolio

  Scenario: Successful event creation
    Given the system is initialized
    And the database contains test data
    And I have an event creation request
    And I am authenticated as a user
    When I retrieve my user information
    Then the user role should be correct
    When I create the event
    Then the event should be created successfully
    When I retrieve the created event
    Then the retrieved event should match the expected event