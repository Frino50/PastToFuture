package Game.Interface
{
   import flash.display.MovieClip;
   import flash.display.SimpleButton;
   import flash.events.Event;
   import flash.events.MouseEvent;
   import flash.net.*;
   import flash.text.TextField;
   
   public class Preloader extends MovieClip
   {
      
      public var ads:MovieClip;
      
      public var btn_sponsor:SimpleButton;
      
      public var progress:TextField;
      
      public var btn_developer:SimpleButton;
      
      public var btn_play:SimpleButton;
      
      public var progress_bar:MovieClip;
      
      public var version:TextField;
      
      private var mGF:*;
      
      private var dispCont:*;
      
      private var percent:int = 0;
      
      public function Preloader()
      {
         super();
      }
      
      public function init(param1:*) : *
      {
         var MGFRAMEWORK:* = param1;
         this.mGF = MGFRAMEWORK;
         this.dispCont = this.mGF.contMENU;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = 0;
         this.y = 0;
         this.addEventListener(Event.ENTER_FRAME,this.showProgress);
         this.btn_sponsor.addEventListener(MouseEvent.CLICK,this.sponsorClick);
         this.btn_developer.addEventListener(MouseEvent.CLICK,this.developerClick);
         this.btn_play.addEventListener(MouseEvent.CLICK,this.playClick);
         this.btn_play.visible = false;
         this.progress.visible = true;
         this.progress.htmlText = String("");
         this.version.htmlText = this.mGF.datMgr.gameVersion;
         trace("init preloader ... ok !");
         this.ads.buttonMode = true;
         this.ads.addEventListener(MouseEvent.CLICK,function(param1:MouseEvent):void
         {
            var _loc2_:URLRequest = new URLRequest("http://bit.ly/12C9CS1");
            navigateToURL(_loc2_,"_blank");
         },false,0,true);
      }
      
      public function destroy() : *
      {
         this.mGF.hostMgr.adRemove();
         this.btn_sponsor.removeEventListener(MouseEvent.CLICK,this.sponsorClick);
         this.btn_developer.removeEventListener(MouseEvent.CLICK,this.developerClick);
         this.btn_play.removeEventListener(MouseEvent.CLICK,this.playClick);
         this.dispCont.removeChild(this);
         trace("destroy preloader ... ok !");
      }
      
      private function sponsorClick(param1:MouseEvent) : void
      {
         var _loc2_:URLRequest = new URLRequest(this.mGF.hostMgr._link_sponsor);
         navigateToURL(_loc2_,"_blank");
      }
      
      private function developerClick(param1:MouseEvent) : void
      {
         var _loc2_:URLRequest = new URLRequest(this.mGF.hostMgr._link_developer);
         navigateToURL(_loc2_,"_blank");
      }
      
      private function playClick(param1:MouseEvent) : void
      {
         this.destroy();
         this.mGF.stageRoot.gotoAndPlay(2);
      }
      
      private function showProgress(param1:Event) : void
      {
         this.percent = Math.round(this.mGF.stageRoot.loaderInfo.bytesLoaded / this.mGF.stageRoot.loaderInfo.bytesTotal * 100);
         this.progress_bar.scaleX = this.percent / 100;
         this.progress.htmlText = String(String(Math.round(this.mGF.stageRoot.loaderInfo.bytesLoaded / 1024)) + " kb / " + String(Math.round(this.mGF.stageRoot.loaderInfo.bytesTotal / 1024)) + " kb");
         if(this.mGF.stageRoot.loaderInfo.bytesLoaded == this.mGF.stageRoot.loaderInfo.bytesTotal)
         {
            trace("Done loading");
            this.removeEventListener(Event.ENTER_FRAME,this.showProgress);
            this.btn_play.visible = true;
            this.progress.visible = false;
         }
      }
   }
}

