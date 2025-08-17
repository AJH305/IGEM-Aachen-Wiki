# Team Aachen 2025 Wiki

Welcome to the repository for the iGEM Team Aachen 2025 Wiki!

For more information on how this wiki works and instructions for making modifications,
visit [How To Wiki](https://2025.igem.wiki/aachen/how-to-wiki).

Most of the content in this repository is licensed under
a [Creative Commons Attribution 4.0 International License](LICENSE).  
An exception is the file [plotly.min.js](aachen-site/assets/plotly.min.js), which is licensed under a MIT License.  
For further details, see [Credits & Licenses](https://2025.igem.wiki/aachen/credits-licenses).

---

## Building and Publishing the App

Due to frequent issues with the iGEM servers, building the web app through GitLab CI may fail. To address this, you can
also build and publish the app locally.

### Building the App Locally

Currently, the repository is set up to build the app locally:

1. **Build the app:**  
   Run the following command:
   ```bash
   ./build.sh
    ```

2. **Serve the app locally:**  
   Start a local server to preview the app by running:
   ```bash
   python serve.py
   ```

3. **Publish the app:**  
   If the app looks correct, add the `./dist` directory to your Git repository:
   ```bash
   git add dist/
   ```
   Commit your changes:
   ```bash
    git commit -m "update built website"
    ```
   Push your updates to the repository:
    ```bash
    git push
    ```

---

### Building the App Using GitLab CI

To switch to building the app using GitLab CI and deploying it to iGEM GitLab Pages:

1. **Modify the `.gitignore` file:**  
   Remove the comment in front of the `./dist` directory from the `.gitignore` file.

2. **Switch CI configuration:**  
   Replace the `.gitlab-ci.yml` file with `.gitlab-ci.yml.remote`.

3. **Publish the app:**  
   Push your changes to the repository:
    ```bash
    git push
    ```
   The CI pipeline will automatically build the app and deploy it to iGEM GitLab Pages.
